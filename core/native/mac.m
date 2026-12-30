// The few calls to macOS that are far shorter in Objective-C than in Rust.
// Everything here is plain C to the outside; core/src/mac.rs is the only
// file that calls it, and all the deciding is done in Rust.

#import <AppKit/AppKit.h>
#import <CoreAudio/AudioHardwareTapping.h>
#import <CoreAudio/CATapDescription.h>
#import <CoreAudio/CoreAudio.h>
#import <IOKit/ps/IOPSKeys.h>
#import <IOKit/ps/IOPowerSources.h>
#import <objc/runtime.h>

// ---- Facts ----------------------------------------------------------------

/// The process of the running app with this bundle id; 0 when it does not run.
/// Never starts it.
int im_pid(const char *bundle) {
    @autoreleasepool {
        for (NSRunningApplication *app in [NSRunningApplication runningApplicationsWithBundleIdentifier:@(bundle)])
            if (!app.terminated) return app.processIdentifier;
        return 0;
    }
}

bool im_on_battery(void) {
    CFTypeRef info = IOPSCopyPowerSourcesInfo();
    if (!info) return false;
    CFStringRef source = IOPSGetProvidingPowerSourceType(info);
    bool battery = source && CFEqual(source, CFSTR(kIOPMBatteryPowerKey));
    CFRelease(info);
    return battery;
}

bool im_low_power(void) {
    return NSProcessInfo.processInfo.lowPowerModeEnabled;
}

/// Whether the hours are counted to 24, as chosen in System Settings.
bool im_24_hours(void) {
    @autoreleasepool {
        NSString *format = [NSDateFormatter dateFormatFromTemplate:@"j" options:0 locale:NSLocale.currentLocale];
        return [format rangeOfString:@"a"].location == NSNotFound;
    }
}

typedef struct {
    uint32_t vendor, model, serial;
    double x, y, width, height;
} im_display;

/// The displays with a picture of their own (one that only copies another is
/// left out), in points from the main one's top left corner.
int im_displays(im_display *out, int most) {
    CGDirectDisplayID ids[32];
    uint32_t count = 0;
    if (CGGetActiveDisplayList(32, ids, &count) != kCGErrorSuccess) return 0;
    int n = 0;
    for (uint32_t i = 0; i < count && n < most; i++) {
        CGDirectDisplayID copied = CGDisplayMirrorsDisplay(ids[i]);
        if (copied != kCGNullDirectDisplay) continue;
        CGRect r = CGDisplayBounds(ids[i]);
        out[n++] = (im_display){CGDisplayVendorNumber(ids[i]), CGDisplayModelNumber(ids[i]), CGDisplaySerialNumber(ids[i]),
                                r.origin.x, r.origin.y, r.size.width, r.size.height};
    }
    return n;
}

typedef struct {
    int32_t pid, layer;
    double x, y, width, height;
} im_window;

/// The windows on screen now, front to back. Places only: no names, which
/// would need a permission.
int im_windows(im_window *out, int most) {
    @autoreleasepool {
        NSArray *all = CFBridgingRelease(CGWindowListCopyWindowInfo(
            kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
        int n = 0;
        for (NSDictionary *one in all) {
            if (n == most) break;
            CGRect r;
            if (!CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)one[(id)kCGWindowBounds], &r)) continue;
            if ([one[(id)kCGWindowAlpha] doubleValue] == 0) continue;
            out[n++] = (im_window){[one[(id)kCGWindowOwnerPID] intValue], [one[(id)kCGWindowLayer] intValue],
                                   r.origin.x, r.origin.y, r.size.width, r.size.height};
        }
        return n;
    }
}

// ---- Notices --------------------------------------------------------------

/// `kind`: 1 a player said something (`text` is its bundle id, a line end and
/// what it said as JSON), 2 an app opened or closed (`text` is its bundle id),
/// 3 the Mac woke, 4 the power changed, 5 another app or Space came to the
/// front, or the displays changed.
typedef void (*im_notice)(int kind, const char *text);
static im_notice heard;

static void power_changed(void *_) {
    if (heard) heard(4, "");
}

static void player_said(NSString *bundle, NSNotification *note) {
    NSMutableDictionary *kept = [NSMutableDictionary dictionary];
    [note.userInfo enumerateKeysAndObjectsUsingBlock:^(id key, id value, BOOL *stop) {
        if ([key isKindOfClass:NSString.class] && ([value isKindOfClass:NSString.class] ||
                                                   ([value isKindOfClass:NSNumber.class] && isfinite([value doubleValue]))))
            kept[key] = value;
    }];
    NSData *json = [NSJSONSerialization dataWithJSONObject:kept options:0 error:nil];
    NSString *text = json ? [[NSString alloc] initWithData:json encoding:NSUTF8StringEncoding] : @"{}";
    heard(1, [NSString stringWithFormat:@"%@\n%@", bundle, text].UTF8String);
}

/// Starts the notices, once; they come on the main thread.
void im_watch(im_notice notice) {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (heard) return;
        heard = notice;
        NSDistributedNotificationCenter *players = NSDistributedNotificationCenter.defaultCenter;
        for (NSArray<NSString *> *one in @[ @[ @"com.apple.Music.playerInfo", @"com.apple.Music" ],
                                            @[ @"com.spotify.client.PlaybackStateChanged", @"com.spotify.client" ] ]) {
            NSString *bundle = one[1];
            // Told at once, also while iMusela is not the app in front.
            id token = [players addObserverForName:one[0] object:nil queue:nil usingBlock:^(NSNotification *note) {
                player_said(bundle, note);
            }];
            CFBridgingRetain(token);
        }
        [players setSuspended:NO];

        NSNotificationCenter *space = NSWorkspace.sharedWorkspace.notificationCenter;
        for (NSString *name in @[ NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidTerminateApplicationNotification ])
            CFBridgingRetain([space addObserverForName:name object:nil queue:nil usingBlock:^(NSNotification *note) {
                NSRunningApplication *app = note.userInfo[NSWorkspaceApplicationKey];
                heard(2, app.bundleIdentifier.UTF8String ?: "");
            }]);
        CFBridgingRetain([space addObserverForName:NSWorkspaceDidWakeNotification object:nil queue:nil
                                        usingBlock:^(NSNotification *note) { heard(3, ""); }]);
        for (NSString *name in @[ NSWorkspaceActiveSpaceDidChangeNotification, NSWorkspaceDidActivateApplicationNotification ])
            CFBridgingRetain([space addObserverForName:name object:nil queue:nil
                                            usingBlock:^(NSNotification *note) { heard(5, ""); }]);
        NSNotificationCenter *own = NSNotificationCenter.defaultCenter;
        CFBridgingRetain([own addObserverForName:NSApplicationDidChangeScreenParametersNotification object:nil queue:nil
                                      usingBlock:^(NSNotification *note) { heard(5, ""); }]);
        CFBridgingRetain([own addObserverForName:NSProcessInfoPowerStateDidChangeNotification object:nil
                                           queue:NSOperationQueue.mainQueue
                                      usingBlock:^(NSNotification *note) { heard(4, ""); }]);
        CFRunLoopSourceRef power = IOPSNotificationCreateRunLoopSource(power_changed, NULL);
        if (power) CFRunLoopAddSource(CFRunLoopGetMain(), power, kCFRunLoopCommonModes);
    });
}

// ---- Hearing the music ----------------------------------------------------

typedef void (*im_samples)(void *context, const float *samples, int count);

typedef struct {
    AudioObjectID tap, device;
    AudioDeviceIOProcID proc;
    CFTypeRef queue;
} im_tap;

static const AudioObjectPropertyAddress PROCESSES = {
    kAudioHardwarePropertyProcessObjectList, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain};

/// The sound system's own numbers for everything `bundle` plays with: the app
/// itself and its helpers (a browser plays from one, named after it).
static NSArray<NSNumber *> *sounds_of(NSString *bundle) {
    UInt32 size = 0;
    if (AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &PROCESSES, 0, NULL, &size) != noErr) return @[];
    NSMutableData *held = [NSMutableData dataWithLength:size];
    AudioObjectID *ids = held.mutableBytes;
    if (AudioObjectGetPropertyData(kAudioObjectSystemObject, &PROCESSES, 0, NULL, &size, ids) != noErr) return @[];
    NSMutableArray *found = [NSMutableArray array];
    AudioObjectPropertyAddress name = {kAudioProcessPropertyBundleID, kAudioObjectPropertyScopeGlobal,
                                       kAudioObjectPropertyElementMain};
    for (UInt32 i = 0; i < size / sizeof(AudioObjectID); i++) {
        CFStringRef text = NULL;
        UInt32 room = sizeof(text);
        if (AudioObjectGetPropertyData(ids[i], &name, 0, NULL, &room, &text) != noErr || !text) continue;
        NSString *own = CFBridgingRelease(text);
        if ([own isEqualToString:bundle] || [own hasPrefix:[bundle stringByAppendingString:@"."]]) [found addObject:@(ids[i])];
    }
    return found;
}

void im_tap_stop(im_tap *tap) {
    if (!tap) return;
    if (tap->proc) {
        AudioDeviceStop(tap->device, tap->proc);
        AudioDeviceDestroyIOProcID(tap->device, tap->proc);
        // Nothing is handed over any more once the queue has run dry.
        dispatch_sync((__bridge dispatch_queue_t)tap->queue, ^{});
    }
    if (tap->device) AudioHardwareDestroyAggregateDevice(tap->device);
    if (tap->tap) AudioHardwareDestroyProcessTap(tap->tap);
    if (tap->queue) CFRelease(tap->queue);
    free(tap);
}

static im_tap *given_up(im_tap *tap) {
    im_tap_stop(tap);
    return NULL;
}

/// Hands what the app of process `pid` plays (the whole Mac when 0, or when
/// that app has made no sound yet) to `samples`, mixed to one channel. It is
/// heard as before. Without the user's permission macOS hands over silence.
im_tap *im_tap_start(int pid, im_samples samples, void *context, double *rate, int *error) {
    @autoreleasepool {
        NSString *bundle = pid ? [NSRunningApplication runningApplicationWithProcessIdentifier:pid].bundleIdentifier : nil;
        NSArray *of = bundle ? sounds_of(bundle) : @[];
        CATapDescription *what = of.count ? [[CATapDescription alloc] initMonoMixdownOfProcesses:of]
                                          : [[CATapDescription alloc] initMonoGlobalTapButExcludeProcesses:@[]];
        what.privateTap = YES;
        what.muteBehavior = CATapUnmuted;
        im_tap *tap = calloc(1, sizeof(im_tap));
        if ((*error = AudioHardwareCreateProcessTap(what, &tap->tap))) return given_up(tap);

        AudioStreamBasicDescription format = {0};
        UInt32 size = sizeof(format);
        AudioObjectPropertyAddress at = {kAudioTapPropertyFormat, kAudioObjectPropertyScopeGlobal,
                                         kAudioObjectPropertyElementMain};
        if ((*error = AudioObjectGetPropertyData(tap->tap, &at, 0, NULL, &size, &format))) return given_up(tap);
        *rate = format.mSampleRate;

        // A private device made of the tap alone: no microphone comes with it.
        NSDictionary *device = @{
            @kAudioAggregateDeviceNameKey : @"iMusela",
            @kAudioAggregateDeviceUIDKey : NSUUID.UUID.UUIDString,
            @kAudioAggregateDeviceIsPrivateKey : @YES,
            @kAudioAggregateDeviceSubDeviceListKey : @[],
            @kAudioAggregateDeviceTapAutoStartKey : @YES,
            @kAudioAggregateDeviceTapListKey :
                @[ @{@kAudioSubTapUIDKey : what.UUID.UUIDString, @kAudioSubTapDriftCompensationKey : @YES} ],
        };
        if ((*error = AudioHardwareCreateAggregateDevice((__bridge CFDictionaryRef)device, &tap->device))) return given_up(tap);

        dispatch_queue_t queue = dispatch_queue_create("iMusela.listen", DISPATCH_QUEUE_SERIAL);
        tap->queue = CFBridgingRetain(queue);
        *error = AudioDeviceCreateIOProcIDWithBlock(
            &tap->proc, tap->device, queue,
            ^(const AudioTimeStamp *now, const AudioBufferList *in, const AudioTimeStamp *inAt, AudioBufferList *out,
              const AudioTimeStamp *outAt) {
                if (!in || !in->mNumberBuffers) return;
                const AudioBuffer *last = &in->mBuffers[in->mNumberBuffers - 1];
                if (last->mData && last->mNumberChannels == 1)
                    samples(context, last->mData, (int)(last->mDataByteSize / sizeof(float)));
            });
        if (*error || (*error = AudioDeviceStart(tap->device, tap->proc))) return given_up(tap);
        return tap;
    }
}

// ---- Windows (all on the main thread) -------------------------------------

/// How a window sits among the others: 0 an app's ordinary window, 1 over
/// everything on every Space (also beside a full-screen app), 2 behind the
/// desktop icons, 3 under every other window.
void im_window_show(void *handle, int kind) {
    NSWindow *window = (__bridge NSWindow *)handle;
    const NSWindowCollectionBehavior stays = NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorIgnoresCycle;
    if (kind == 1) {
        window.level = NSFloatingWindowLevel;
        window.collectionBehavior = stays | NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorStationary;
    } else if (kind == 2) {
        window.level = CGWindowLevelForKey(kCGDesktopWindowLevelKey);
        window.collectionBehavior = stays | NSWindowCollectionBehaviorStationary;
        window.ignoresMouseEvents = YES;
    } else if (kind == 3) {
        window.level = NSNormalWindowLevel - 1;
        window.collectionBehavior = stays | NSWindowCollectionBehaviorStationary;
    }
    // Shown without making iMusela the app in front.
    [window orderFrontRegardless];
}

static NSRunningApplication *before;

/// Gives the window the keyboard, or gives it back to the app that had it.
void im_window_typing(void *handle, bool on) {
    NSWindow *window = (__bridge NSWindow *)handle;
    if (on) {
        NSRunningApplication *front = NSWorkspace.sharedWorkspace.frontmostApplication;
        if (front && front.processIdentifier != getpid()) before = front;
        [NSApp activateIgnoringOtherApps:YES];
        [window makeKeyAndOrderFront:nil];
    } else {
        if (window.keyWindow && before && !before.terminated) [before activateWithOptions:0];
        before = nil;
    }
}

/// Told by the system when the mouse comes over a window and leaves it.
@interface ImHover : NSObject
@property(copy) NSString *label;
@property void (*tell)(const char *, bool);
@end
@implementation ImHover
- (void)mouseEntered:(NSEvent *)event {
    self.tell(self.label.UTF8String, true);
}
- (void)mouseExited:(NSEvent *)event {
    self.tell(self.label.UTF8String, false);
}
@end

/// Tells when the mouse is over the window, also while another app is in
/// front: a web page only hears of the mouse in the active window.
void im_window_hover(void *handle, const char *label, void (*tell)(const char *, bool)) {
    static const char KEY;
    NSWindow *window = (__bridge NSWindow *)handle;
    if (objc_getAssociatedObject(window, &KEY)) return;
    ImHover *hover = [ImHover new];
    hover.label = @(label);
    hover.tell = tell;
    objc_setAssociatedObject(window, &KEY, hover, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
    [window.contentView addTrackingArea:[[NSTrackingArea alloc]
        initWithRect:NSZeroRect
             options:NSTrackingMouseEnteredAndExited | NSTrackingActiveAlways | NSTrackingInVisibleRect
               owner:hover
            userInfo:nil]];
}

/// The picture in the Dock, from PNG bytes; the app's own when there are none.
void im_dock_icon(const uint8_t *png, size_t length) {
    NSImage *image = png ? [[NSImage alloc] initWithData:[NSData dataWithBytes:png length:length]] : nil;
    dispatch_async(dispatch_get_main_queue(), ^{
        NSApp.applicationIconImage = image;
    });
}
