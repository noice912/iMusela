// The emoji set beside a word of the lyrics, for the words that have one:
// "fire" 🔥, "hearts" ❤️, "dancing" 💃. Pure.

const EMOJI: Record<string, string> = {
  // Feelings
  love: "❤️", loved: "❤️", lover: "❤️", heart: "❤️", hearts: "❤️", heartbreak: "💔", heartbroken: "💔",
  broken: "💔", kiss: "💋", kisses: "💋", cry: "😢", crying: "😭", cried: "😢", tears: "😭", tear: "😢",
  smile: "😊", smiling: "😊", happy: "😊", laugh: "😂", laughing: "😂", sad: "😔", angry: "😠", mad: "😠",
  scared: "😨", afraid: "😨", crazy: "🤪", sorry: "🙏", pray: "🙏", praying: "🙏", prayer: "🙏", god: "🙏",
  blessed: "🙏", cool: "😎", sleep: "😴", sleeping: "😴", dream: "💭", dreams: "💭", dreaming: "💭",
  thinking: "🤔", lonely: "🥀", alone: "🥀", hurt: "🤕", pain: "🤕", sick: "🤒",
  // Body
  eyes: "👀", eye: "👁️", looking: "👀", watch: "👀", watching: "👀", hands: "🙌",
  hand: "✋", lips: "👄", mouth: "👄", brain: "🧠", mind: "🧠",   voice: "🎙️", muscle: "💪", strong: "💪", strength: "💪", feet: "👣", walk: "🚶", walking: "🚶",
  run: "🏃", running: "🏃", ran: "🏃", dance: "💃", dancing: "💃", dancer: "💃", baby: "👶", girl: "👧",
  boy: "👦", woman: "👩", queen: "👑", king: "👑", crown: "👑", ghost: "👻", devil: "😈",
  angel: "😇", angels: "😇", skull: "💀", dead: "💀", die: "💀", dying: "💀", death: "💀", alien: "👽",
  // Things
  money: "💰", cash: "💵", rich: "💰", bands: "💵", dollar: "💵", dollars: "💵", racks: "💵", gold: "🥇",
  diamond: "💎", diamonds: "💎", ice: "🧊", ring: "💍", rings: "💍", phone: "📱", call: "📞", calling: "📞",
  car: "🚗", cars: "🚗", drive: "🚗", driving: "🚗", ride: "🚗", riding: "🚗", whip: "🏎️", fast: "⚡",
  plane: "✈️", fly: "✈️", flying: "🕊️", jet: "✈️", boat: "🛥️", ship: "🚢", train: "🚆", bike: "🚲",
  house: "🏠", door: "🚪", key: "🔑", keys: "🔑", lock: "🔒", gun: "🔫", knife: "🔪", bomb: "💣",
  gift: "🎁", party: "🎉", birthday: "🎂", cake: "🎂", candle: "🕯️", book: "📖", letter: "✉️", camera: "📸",
  picture: "📸", photo: "📸", clock: "⏰", tv: "📺", radio: "📻", game: "🎮", games: "🎮",
  shoes: "👟", sneakers: "👟", dress: "👗", glasses: "👓", bag: "👜", chain: "⛓️", chains: "⛓️",
  // Music
  music: "🎵", song: "🎵", songs: "🎵", sing: "🎤", singing: "🎤", mic: "🎤", beat: "🥁", drum: "🥁",
  drums: "🥁", guitar: "🎸", piano: "🎹", headphones: "🎧", rhythm: "🎶", melody: "🎶",
  // Food and drink
  drink: "🍸", drinking: "🍹", drunk: "🥴", wine: "🍷", beer: "🍺", champagne: "🍾", whiskey: "🥃",
  coffee: "☕", tea: "🍵", water: "💧", food: "🍔", pizza: "🍕", candy: "🍬", sugar: "🍬", sweet: "🍭",
  honey: "🍯", cherry: "🍒", peach: "🍑", apple: "🍎", lemon: "🍋", lemonade: "🍋", strawberry: "🍓",
  milk: "🥛", bread: "🍞", cookie: "🍪", icecream: "🍦", smoke: "💨", smoking: "🚬",   // Nature
  fire: "🔥", burn: "🔥", burning: "🔥", flame: "🔥", flames: "🔥", hot: "🔥", lit: "🔥", heat: "🔥",
  cold: "🥶", freeze: "🥶", frozen: "🥶", snow: "❄️", rain: "🌧️", raining: "🌧️", storm: "⛈️", thunder: "⛈️",
  lightning: "⚡", wind: "🌬️", cloud: "☁️", clouds: "☁️", sky: "🌌", sun: "☀️", sunshine: "☀️",
  sunny: "☀️", moon: "🌙", star: "⭐", stars: "⭐", night: "🌙", tonight: "🌙", midnight: "🌙",   morning: "🌅", sunset: "🌇", rainbow: "🌈", ocean: "🌊", sea: "🌊", wave: "🌊", waves: "🌊", beach: "🏖️",
  river: "🏞️", mountain: "⛰️", mountains: "⛰️", earth: "🌍", world: "🌍", planet: "🪐", space: "🚀",
  rocket: "🚀", flower: "🌸", flowers: "🌸", rose: "🌹", roses: "🌹", tree: "🌳", trees: "🌳", leaf: "🍃",
  garden: "🌷", dog: "🐶", dogs: "🐶", cat: "🐱", cats: "🐱", bird: "🐦", birds: "🐦", snake: "🐍",
  lion: "🦁", tiger: "🐯", wolf: "🐺", wolves: "🐺", horse: "🐎", butterfly: "🦋", butterflies: "🦋",
  bee: "🐝", fish: "🐟", shark: "🦈", goat: "🐐", monkey: "🐒", bear: "🐻", bunny: "🐰", spider: "🕷️",
  // Places and the rest
  city: "🏙️", street: "🛣️", streets: "🛣️", road: "🛣️", highway: "🛣️", club: "🪩", church: "⛪",
  school: "🏫", hospital: "🏥", jail: "🔒", prison: "🔒", heaven: "☁️", hell: "🔥", paradise: "🌴",
  america: "🗽", war: "⚔️", fight: "🥊", fighting: "🥊", win: "🏆", winning: "🏆", winner: "🏆",
  champion: "🏆", hundred: "💯",   light: "💡", lights: "💡", dark: "🌑", darkness: "🌑", magic: "✨", shine: "✨", shining: "✨",
  sparkle: "✨",   forever: "♾️", infinity: "♾️", lucky: "🍀", luck: "🍀", poison: "☠️", drugs: "💊", pill: "💊",
  pills: "💊", sex: "🔞", sexy: "🔥", boss: "😎", vibe: "✨", vibes: "✨", mood: "🎭",
  goodbye: "👋", hello: "👋", bye: "👋",
  // Sports
  football: "⚽", soccer: "⚽", basketball: "🏀", baseball: "⚾", tennis: "🎾", golf: "⛳", hockey: "🏒", boxing: "🥊",
  boxer: "🥊", skateboard: "🛹", skate: "🛹", skating: "⛸️", ski: "⛷️", skiing: "⛷️", surf: "🏄", surfing: "🏄",
  swim: "🏊", swimming: "🏊", medal: "🏅", trophy: "🏆", goal: "🥅", touchdown: "🏈", bowling: "🎳", volleyball: "🏐",
  olympics: "🏅", marathon: "🏃", gym: "🏋️", workout: "🏋️", yoga: "🧘", karate: "🥋",
  // Weather and seasons
  summer: "🌞", winter: "❄️", spring: "🌱", autumn: "🍂", tornado: "🌪️", hurricane: "🌀", fog: "🌫️", foggy: "🌫️",
  rainy: "🌧️", umbrella: "☂️", snowflake: "❄️", snowman: "⛄", sunrise: "🌅", thunderstorm: "⛈️", hail: "🌨️",
  breeze: "🌬️", cloudy: "☁️", sunlight: "☀️", moonlight: "🌙", volcano: "🌋", flood: "🌊", desert: "🏜️", weather: "🌦️",
  rainfall: "🌧️", snowing: "🌨️", windy: "🌬️",
  // Getting around
  bus: "🚌", taxi: "🚕", cab: "🚕", truck: "🚚", subway: "🚇", tram: "🚊", helicopter: "🚁", motorcycle: "🏍️",
  motorbike: "🏍️", scooter: "🛴", airplane: "✈️", airport: "🛫", sailing: "⛵", sail: "⛵", canoe: "🛶", ambulance: "🚑",
  police: "🚓", tractor: "🚜", limousine: "🚘", limo: "🚘", racecar: "🏎️", fuel: "⛽", parachute: "🪂", ufo: "🛸",
  spaceship: "🚀", anchor: "⚓",
  // More animals
  puppy: "🐶", kitten: "🐱", kitty: "🐱", mouse: "🐭", rabbit: "🐰", fox: "🦊", panda: "🐼", koala: "🐨", elephant: "🐘",
  giraffe: "🦒", zebra: "🦓", dolphin: "🐬", whale: "🐳", octopus: "🐙", turtle: "🐢", frog: "🐸", owl: "🦉", eagle: "🦅",
  dove: "🕊️", crow: "🐦‍⬛", raven: "🐦‍⬛", unicorn: "🦄", dragon: "🐉", dinosaur: "🦖", penguin: "🐧", pig: "🐷", cow: "🐮",
  chicken: "🐔", duck: "🦆", deer: "🦌", squirrel: "🐿️", bat: "🦇", ant: "🐜", snail: "🐌", parrot: "🦜", peacock: "🦚",
  flamingo: "🦩", jellyfish: "🪼", crab: "🦀", lobster: "🦞",
  // More food
  burger: "🍔", fries: "🍟", hotdog: "🌭", taco: "🌮", burrito: "🌯", sushi: "🍣", noodles: "🍜", ramen: "🍜", rice: "🍚",
  pasta: "🍝", spaghetti: "🍝", sandwich: "🥪", salad: "🥗", soup: "🍲", egg: "🥚", eggs: "🥚", cheese: "🧀", chocolate: "🍫",
  popcorn: "🍿", donut: "🍩", doughnut: "🍩", pie: "🥧", cupcake: "🧁", lollipop: "🍭", banana: "🍌", grapes: "🍇",
  watermelon: "🍉", pineapple: "🍍", mango: "🥭", coconut: "🥥", avocado: "🥑", orange: "🍊", blueberry: "🫐", pancake: "🥞",
  waffle: "🧇", juice: "🧃", soda: "🥤", smoothie: "🥤",
  // More feelings
  excited: "🤩", nervous: "😬", shy: "😳", bored: "🥱", tired: "😴", jealous: "😒", peace: "☮️", peaceful: "😌", hope: "🤞",
  wish: "🌠", proud: "😤", surprised: "😮", shocked: "😱", confused: "😕", embarrassed: "😳", thankful: "🙏", grateful: "🙏",
  joy: "😁", lol: "😂", hug: "🤗", hugs: "🤗", wink: "😉", cheers: "🥂", sigh: "😮‍💨", yawn: "🥱", scream: "😱",
  screaming: "😱", heartbeat: "💓", crush: "😍", beautiful: "😍", gorgeous: "😍", worried: "😟", anxious: "😰",
  relaxed: "😌", hungry: "😋", yummy: "😋", silly: "🤪", awkward: "😅", brave: "🦁",
  // Colours
  red: "🔴", blue: "🔵", green: "🟢", yellow: "🟡", purple: "🟣", pink: "🩷", grey: "🩶", gray: "🩶", violet: "🟣",
  crimson: "🔴", scarlet: "🔴", turquoise: "🩵", indigo: "🟣", lavender: "💜", neon: "🌈", silver: "🥈", golden: "🌟",
  colours: "🎨", colors: "🎨", paint: "🎨",
  // Days and holidays
  evening: "🌆", afternoon: "🌤️", weekend: "🎉", monday: "📅", tuesday: "📅", wednesday: "📅", thursday: "📅", friday: "🎉",
  saturday: "🎉", sunday: "☀️", calendar: "📅", christmas: "🎄", xmas: "🎄", halloween: "🎃", valentine: "💝",
  thanksgiving: "🦃", easter: "🐣", holiday: "🏖️", vacation: "🏝️", anniversary: "💐", wedding: "💒", graduation: "🎓",
  hourglass: "⏳", tomorrow: "⏩", yesterday: "⏪", fireworks: "🎆",
  // Space
  galaxy: "🌌", universe: "🌌", astronaut: "🧑‍🚀", comet: "☄️", meteor: "☄️", satellite: "🛰️", telescope: "🔭",
  orbit: "🪐", saturn: "🪐", mars: "🔴", jupiter: "🪐", venus: "♀️", cosmos: "🌌", cosmic: "🌌", starlight: "✨",
  stardust: "✨", eclipse: "🌑", gravity: "🍎",
  // Plants
  sunflower: "🌻", tulip: "🌷", daisy: "🌼", lily: "🪷", lotus: "🪷", blossom: "🌸", cactus: "🌵", palm: "🌴", forest: "🌲",
  jungle: "🌴", grass: "🌱", seed: "🌱", seeds: "🌱", mushroom: "🍄", clover: "🍀", bouquet: "💐", petal: "🌸", petals: "🌸",
  vine: "🌿", herb: "🌿", maple: "🍁", oak: "🌳", bloom: "🌸", blooming: "🌸",
  // Clothes
  shirt: "👕", tshirt: "👕", jeans: "👖", jacket: "🧥", coat: "🧥", hoodie: "🧥", hat: "🎩", cap: "🧢", scarf: "🧣",
  gloves: "🧤", socks: "🧦", boots: "👢", heels: "👠", lipstick: "💄", makeup: "💄", perfume: "🌸", necklace: "📿",
  earrings: "💎", bracelet: "📿", watches: "⌚", sunglasses: "🕶️", bikini: "👙", suit: "🤵", tie: "👔", uniform: "👮",
  backpack: "🎒", purse: "👛", wallet: "👛", jewelry: "💎", jewellery: "💎",
  // Phones and computers
  laptop: "💻", computer: "💻", internet: "🌐", online: "🌐", wifi: "📶", texting: "💬", message: "💬", messages: "💬",
  email: "📧", selfie: "🤳", battery: "🔋", robot: "🤖", keyboard: "⌨️", printer: "🖨️", speaker: "🔊", volume: "🔊",
  notification: "🔔", download: "📥", upload: "📤", password: "🔑",
  // Places
  paris: "🗼", london: "💂", tokyo: "🗼", japan: "🗾", hollywood: "🎬", vegas: "🎰", texas: "🤠", california: "🌴",
  miami: "🌴", hawaii: "🌺", africa: "🌍", europe: "🌍", asia: "🌏", rome: "🏛️", venice: "🛶", alaska: "🏔️", island: "🏝️",
  castle: "🏰", palace: "🏰", bridge: "🌉", tower: "🗼", stadium: "🏟️", museum: "🏛️", hotel: "🏨", bank: "🏦", farm: "🚜",
  village: "🏘️", downtown: "🏙️", neighborhood: "🏘️", neighbourhood: "🏘️",
  // More music
  violin: "🎻", trumpet: "🎺", saxophone: "🎷", sax: "🎷", bass: "🎸", concert: "🎤", album: "💿", vinyl: "💿",
  playlist: "🎶", chorus: "🎶", lyrics: "📝", dj: "🎧", disco: "🪩", remix: "🎛️", studio: "🎙️", tune: "🎵", tunes: "🎵",
  harmony: "🎶", orchestra: "🎻", rap: "🎤", rapper: "🎤", rock: "🤘", jazz: "🎷",
  // Home
  bed: "🛏️", bedroom: "🛏️", pillow: "🛏️", couch: "🛋️", sofa: "🛋️", window: "🪟", windows: "🪟", kitchen: "🍳",
  mirror: "🪞", mirrors: "🪞", shower: "🚿", bath: "🛁", bathtub: "🛁", chair: "🪑", lamp: "💡", backyard: "🏡", broom: "🧹",
  // School
  teacher: "🧑‍🏫", homework: "📝", pencil: "✏️", pen: "🖊️", exam: "📝", graduate: "🎓", college: "🎓", math: "➗",
  lesson: "📚", lessons: "📚", books: "📚", library: "📚", paper: "📄", notebook: "📓", classroom: "🏫",
  // Fantasy
  dragons: "🐉", wizard: "🧙", fairy: "🧚", fairytale: "🧚", sword: "🗡️", mermaid: "🧜", vampire: "🧛", zombie: "🧟",
  zombies: "🧟", witch: "🧙", wand: "🪄", potion: "🧪", genie: "🧞", monster: "👹", monsters: "👹", spell: "🪄",
  // Jobs
  doctor: "🧑‍⚕️", nurse: "🧑‍⚕️", cop: "👮", cops: "👮", firefighter: "🧑‍🚒", chef: "🧑‍🍳", farmer: "🧑‍🌾", pilot: "🧑‍✈️",
  soldier: "🪖", soldiers: "🪖", painter: "🧑‍🎨", office: "🏢", judge: "🧑‍⚖️", lawyer: "⚖️", scientist: "🧑‍🔬",
  mechanic: "🧑‍🔧",
  // Games and toys
  dice: "🎲", cards: "🃏", chess: "♟️", puzzle: "🧩", puzzles: "🧩", kite: "🪁", toy: "🧸", toys: "🧸", teddy: "🧸",
  balloon: "🎈", balloons: "🎈", yoyo: "🪀", joker: "🃏", controller: "🎮", darts: "🎯", target: "🎯",
  // Tools
  hammer: "🔨", wrench: "🔧", screw: "🔩", nails: "💅", ladder: "🪜", shovel: "⛏️", axe: "🪓", magnet: "🧲", rope: "🪢",
  toolbox: "🧰", scissors: "✂️", bucket: "🪣", brush: "🖌️", plug: "🔌", bulb: "💡", flashlight: "🔦", compass: "🧭",
  // Sea and wings
  sharks: "🦈", shell: "🐚", seashell: "🐚", seashells: "🐚", coral: "🪸", sailor: "⚓", sailors: "⚓", lighthouse: "🗼",
  mermaids: "🧜", doves: "🕊️", swan: "🦢", swans: "🦢", bees: "🐝", ants: "🐜", ladybug: "🐞", firefly: "✨",
  fireflies: "✨",
  // Family
  mom: "👩", mama: "👩", mommy: "👩", mother: "👩", dad: "👨", daddy: "👨", papa: "👨", father: "👨", brother: "👦",
  brothers: "👦", sister: "👧", sisters: "👧", family: "👨‍👩‍👧", grandma: "👵", grandmother: "👵", grandpa: "👴",
  grandfather: "👴", daughter: "👧", cousin: "🧑", twins: "👯", kids: "🧒", children: "🧒",
  // Weddings
  bride: "👰", groom: "🤵", marry: "💍", married: "💍", marriage: "💍", vow: "💍", vows: "💍", honeymoon: "🏝️", fiance: "💍",
  engaged: "💍", proposal: "💍",
  // Gems
  ruby: "💎", emerald: "💎", sapphire: "💎", pearl: "🦪", pearls: "🦪", crystal: "🔮", crystals: "🔮", jewel: "💎",
  jewels: "💎", gem: "💎", gems: "💎", treasure: "💰",
  // Outdoors
  rivers: "🏞️", woods: "🌲", canyon: "🏜️", valley: "🏞️", waterfall: "💦", cave: "🕳️", lake: "🏞️", hill: "⛰️",
  hills: "⛰️", meadow: "🌼",
  // Landmarks
  broadway: "🎭", egypt: "🐫", pyramid: "🔺", pyramids: "🔺", temple: "🛕",
  // Messages
  text: "💬", texts: "💬", dm: "📩", inbox: "📥", offline: "📴",
  // Vegetables
  carrot: "🥕", potato: "🥔", tomato: "🍅", corn: "🌽", pumpkin: "🎃", onion: "🧅", garlic: "🧄", pepper: "🌶️",
  cucumber: "🥒", broccoli: "🥦", lettuce: "🥬", beans: "🫘", peas: "🫛",
  // Science
  science: "🔬", microscope: "🔬", chemistry: "🧪", experiment: "🧪", laboratory: "🧪", lab: "🧪", atom: "⚛️", dna: "🧬",
  electric: "⚡", electricity: "⚡",
  // Mail
  envelope: "✉️", mailbox: "📫", package: "📦", parcel: "📦", postman: "📮",
  // Small creatures
  sheep: "🐑", lamb: "🐑", rooster: "🐓", worm: "🪱", bug: "🐛", caterpillar: "🐛", robin: "🐦", hamster: "🐹",
  // Coins
  coin: "🪙", cents: "🪙", penny: "🪙", nickel: "🪙", piggy: "🐷", jackpot: "💰",
  // Lights
  lantern: "🏮", torch: "🔦", spotlight: "🔦", firework: "🎆", sparkler: "🎇", glow: "✨",
  // More body
  foot: "🦶", nose: "👃", ear: "👂", tooth: "🦷", teeth: "🦷", bone: "🦴", fist: "✊", finger: "👆",
  // Instruments
  flute: "🪈", microphone: "🎤", banjo: "🪕", accordion: "🪗", cassette: "📼", stereo: "📻", record: "💿",
  // Star signs
  aries: "♈", taurus: "♉", gemini: "♊", virgo: "♍", libra: "♎", scorpio: "♏", sagittarius: "♐", capricorn: "♑",
  aquarius: "♒", pisces: "♓", zodiac: "♈", horoscope: "🔮",
  // Circus
  circus: "🎪", clown: "🤡", juggle: "🤹", juggler: "🤹", acrobat: "🤸", magician: "🪄", carnival: "🎡", ferris: "🎡",
  // Camping
  camping: "⛺", camp: "⛺", tent: "⛺", campfire: "🔥", hike: "🥾", hiking: "🥾", trail: "🥾", cabin: "🛖",
  // Sand and snow
  sand: "🏖️", sunscreen: "🧴", tide: "🌊", sled: "🛷", mittens: "🧤", icicle: "🧊", blizzard: "🌨️",
  // Celebrations
  confetti: "🎊", celebrate: "🎉", celebration: "🎉", pinata: "🪅", fiesta: "🎉",
  // Spooky
  spooky: "👻", haunted: "👻", costume: "🎭", mask: "🎭",
  // The West
  cowboy: "🤠", cowgirl: "🤠", rodeo: "🐎", ranch: "🐄", saddle: "🐎", lasso: "🤠", sheriff: "🤠",
  // Times of day
  dawn: "🌅", dusk: "🌆", twilight: "🌆", noon: "☀️", daylight: "☀️",
  // Breakfast and bakery
  bakery: "🥐", croissant: "🥐", bagel: "🥯", pretzel: "🥨", dumpling: "🥟", cereal: "🥣", steak: "🥩", bacon: "🥓",
  butter: "🧈", cafe: "☕", jalapeno: "🌶️",
  // Bath time
  soap: "🧼", towel: "🧺", toothbrush: "🪥", bubble: "🫧", bubbles: "🫧", comb: "🪮",
  // Bedtime
  blanket: "🛌", mattress: "🛏️", lullaby: "🎶", bedtime: "🛌", nap: "😴", snore: "😴", nightmare: "😱",
  // Desk
  glue: "🧴", crayon: "🖍️", ruler: "📏", paperclip: "📎", diary: "📔", journal: "📓", poem: "📜", poetry: "📜",
  // Rescue
  firetruck: "🚒", siren: "🚨", bandage: "🩹", fireman: "🧑‍🚒", helmet: "⛑️",
  // Shapes
  circle: "⭕", square: "🟥", triangle: "🔺", cube: "🧊", spiral: "🌀", zigzag: "〰️", dots: "⚫",
  // Kinds of music
  blues: "🎷", reggae: "🎶", hiphop: "🎤", opera: "🎭", choir: "🎶", band: "🎸", karaoke: "🎤", ballad: "🎶",
  // Dances
  ballet: "🩰", ballerina: "🩰", tango: "💃", salsa: "💃", waltz: "💃", breakdance: "🕺", dancefloor: "🪩",
  // Drinks
  cocoa: "☕", milkshake: "🥤", boba: "🧋", cola: "🥤",
  // Hobbies
  painting: "🎨", drawing: "✏️", knitting: "🧶", gardening: "🌱", fishing: "🎣", cooking: "🍳", baking: "🧁", reading: "📖",
  photography: "📷", sewing: "🧵",
  // Tender words
  cuddle: "🤗", romance: "💕", romantic: "💕", sweetheart: "💕", darling: "💕", sleepy: "😴", dizzy: "😵‍💫",
  // Getting ready
  haircut: "💇", shampoo: "🧴", lotion: "🧴", glitter: "✨",
  // More fantasy
  elf: "🧝", troll: "🧌", ogre: "👹", phoenix: "🐦‍🔥",
  // More sea
  seal: "🦭", starfish: "⭐", squid: "🦑", shrimp: "🦐",
  // Screens
  charger: "🔌", screen: "🖥️", emoji: "😀", video: "📹", app: "📱",
  // Tumbling and wrestling
  wrestling: "🤼", wrestler: "🤼", wrestle: "🤼", cartwheel: "🤸", somersault: "🤸", gymnast: "🤸", gymnastics: "🤸",
  acrobatics: "🤸", trampoline: "🤸", handball: "🤾", juggling: "🤹",
  // Wild animals
  kangaroo: "🦘", sloth: "🦥", otter: "🦦", hedgehog: "🦔", beaver: "🦫", bison: "🦬", llama: "🦙", hippo: "🦛", rhino: "🦏",
  gorilla: "🦍", orangutan: "🦧", skunk: "🦨", raccoon: "🦝", chipmunk: "🐿️", camel: "🐫", dodo: "🦤", mammoth: "🦣",
  walrus: "🦭", moose: "🫎", donkey: "🫏", boar: "🐗",
  // Creepy crawlies
  beetle: "🪲", mosquito: "🦟", scorpion: "🦂",
  // More sports
  judo: "🥋", rugby: "🏉", badminton: "🏸", archery: "🏹", rowing: "🚣", snowboard: "🏂", sledding: "🛷",
  // Pantry
  stew: "🍲", curry: "🍛", peanut: "🥜", chestnut: "🌰", kiwi: "🥝", olive: "🫒", chili: "🌶️",
  // Boats and wheels
  sailboat: "⛵", kayak: "🛶", ferry: "⛴️", bicycle: "🚲", van: "🚐",
  // More weather
  drizzle: "🌦️", cyclone: "🌀", typhoon: "🌀", monsoon: "🌧️", sleet: "🌨️", hailstorm: "🌨️", frost: "❄️",
  snowfall: "🌨️", raindrop: "💧", puddle: "💧", heatwave: "🥵", overcast: "☁️", mist: "🌫️", misty: "🌫️", stormy: "⛈️",
  // Toys
  doll: "🪆", boomerang: "🪃", frisbee: "🥏", lego: "🧱",
  // More jobs
  detective: "🕵️", artist: "🧑‍🎨", singer: "🧑‍🎤", plumber: "🔧", builder: "👷", ninja: "🥷", baker: "🧑‍🍳",
  fisherman: "🎣", lifeguard: "🛟", mailman: "📬",
  // More buildings
  mosque: "🕌", factory: "🏭", hut: "🛖", skyscraper: "🏙️", motel: "🏨",
  // More clothes
  sandals: "👡", swimsuit: "🩱", handbag: "👜", kimono: "👘", sari: "🥻",
  // Spanish feelings
  amor: "❤️", corazon: "❤️", beso: "💋", besame: "💋", lagrima: "😢", llorar: "😢", sonrisa: "😊", feliz: "😊",
  triste: "😔", sueno: "💭", dios: "🙏", reina: "👑", rey: "👑", chica: "👧", chico: "👦", nena: "👧", muerte: "💀",
  diablo: "😈",
  // Spanish nature
  fuego: "🔥", luna: "🌙", sol: "☀️", estrella: "⭐", cielo: "🌌", mar: "🌊", playa: "🏖️", lluvia: "🌧️", noche: "🌙",
  flor: "🌸", rosa: "🌹", arcoiris: "🌈", nube: "☁️", viento: "🌬️", tierra: "🌍", montana: "⛰️",
  // Spanish things
  oro: "🥇", diamante: "💎", dinero: "💰", plata: "💰", baile: "💃", bailar: "💃", bailando: "💃", musica: "🎵",
  cancion: "🎵", guitarra: "🎸", carro: "🚗", coche: "🚗", moto: "🏍️", avion: "✈️", casa: "🏠", telefono: "📱", gato: "🐱",
  perro: "🐶", caballo: "🐎", pajaro: "🐦", tequila: "🥃", cerveza: "🍺", vino: "🍷",
  // French feelings and nature
  amour: "❤️", coeur: "❤️", cœur: "❤️", bisou: "💋", larme: "😢", pleurer: "😢", sourire: "😊", heureux: "😊", reve: "💭",
  reine: "👑", roi: "👑", fille: "👧", garcon: "👦", mort: "💀", diable: "😈", feu: "🔥", lune: "🌙", soleil: "☀️",
  etoile: "⭐", ciel: "🌌", mer: "🌊", plage: "🏖️", pluie: "🌧️", nuit: "🌙", fleur: "🌸", nuage: "☁️", terre: "🌍",
  montagne: "⛰️",
  // French things
  argent: "💰", danse: "💃", danser: "💃", musique: "🎵", chanson: "🎵", voiture: "🚗", maison: "🏠", chien: "🐶",
  cheval: "🐎", oiseau: "🐦", vin: "🍷", biere: "🍺",
  // Portuguese
  coracao: "❤️", beijo: "💋", chorar: "😢", sorriso: "😊", sonho: "💭", rainha: "👑", rei: "👑", menina: "👧", menino: "👦",
  morte: "💀", diabo: "😈", fogo: "🔥", lua: "🌙", estrela: "⭐", ceu: "🌌", praia: "🏖️", chuva: "🌧️", noite: "🌙",
  nuvem: "☁️", vento: "🌬️", terra: "🌍", montanha: "⛰️", dinheiro: "💰", danca: "💃", dancar: "💃", cancao: "🎵",
  cachorro: "🐶", cavalo: "🐎", passaro: "🐦", cerveja: "🍺", vinho: "🍷", saudade: "🥀",
  // German
  liebe: "❤️", herz: "❤️", kuss: "💋", tranen: "😭", weinen: "😢", lacheln: "😊", glucklich: "😊", traurig: "😔",
  traum: "💭", konigin: "👑", konig: "👑", madchen: "👧", junge: "👦", tod: "💀", teufel: "😈", feuer: "🔥", mond: "🌙",
  sonne: "☀️", sterne: "⭐", himmel: "🌌", meer: "🌊", regen: "🌧️", nacht: "🌙", blume: "🌸", wolke: "☁️", erde: "🌍",
  berg: "⛰️", geld: "💰", tanzen: "💃", tanz: "💃", musik: "🎵", auto: "🚗", haus: "🏠", hund: "🐶", katze: "🐱", pferd: "🐎",
  vogel: "🐦", bier: "🍺", wein: "🍷",
  // Italian
  amore: "❤️", cuore: "❤️", bacio: "💋", lacrime: "😭", piangere: "😢", felice: "😊", sogno: "💭", regina: "👑",
  ragazza: "👧", ragazzo: "👦", diavolo: "😈", fuoco: "🔥", stella: "⭐", stelle: "⭐", notte: "🌙", fiore: "🌸", fiori: "🌸",
  nuvola: "☁️", montagna: "⛰️", spiaggia: "🏖️", pioggia: "🌧️", soldi: "💰", ballare: "💃", ballo: "💃", canzone: "🎵",
  macchina: "🚗", gatto: "🐱", cavallo: "🐎", uccello: "🐦", birra: "🍺",
  // Dutch
  liefde: "❤️", hart: "❤️", kus: "💋", huilen: "😢", lachen: "😂", glimlach: "😊", gelukkig: "😊", verdrietig: "😔",
  droom: "💭", dromen: "💭", koningin: "👑", koning: "👑", meisje: "👧", jongen: "👦", dood: "💀", duivel: "😈", vuur: "🔥",
  maan: "🌙", zon: "☀️", ster: "⭐", sterren: "⭐", hemel: "☁️", zee: "🌊", bloem: "🌸", bloemen: "🌸", wolk: "☁️",
  wolken: "☁️", aarde: "🌍", dansen: "💃", muziek: "🎵", huis: "🏠", hond: "🐶", kat: "🐱", paard: "🐎", wijn: "🍷",
  regenboog: "🌈", sneeuw: "❄️",
  // Turkish
  kalp: "❤️", opucuk: "💋", gozyasi: "😭", aglamak: "😢", gulumseme: "😊", mutlu: "😊", uzgun: "😔", ruya: "💭",
  kralice: "👑", kral: "👑", kiz: "👧", oglan: "👦", olum: "💀", seytan: "😈", ates: "🔥", gunes: "☀️", yildiz: "⭐",
  yildizlar: "⭐", deniz: "🌊", yagmur: "🌧️", gece: "🌙", cicek: "🌸", cicekler: "🌸", bulut: "☁️", dunya: "🌍", dag: "⛰️",
  muzik: "🎵", sarki: "🎵", araba: "🚗", kopek: "🐶", kedi: "🐱", bira: "🍺", sarap: "🍷", kelebek: "🦋", ruzgar: "🌬️",
  // Polish
  milosc: "❤️", serce: "❤️", pocalunek: "💋", lzy: "😭", plakac: "😢", usmiech: "😊", szczesliwy: "😊", smutny: "😔",
  marzenie: "💭", krolowa: "👑", krol: "👑", dziewczyna: "👧", chlopak: "👦", smierc: "💀", diabel: "😈", ogien: "🔥",
  ksiezyc: "🌙", slonce: "☀️", gwiazda: "⭐", gwiazdy: "⭐", niebo: "☁️", morze: "🌊", deszcz: "🌧️", noc: "🌙",
  kwiat: "🌸", kwiaty: "🌸", chmura: "☁️", ziemia: "🌍", gora: "⛰️", pieniadze: "💰", taniec: "💃", tanczyc: "💃",
  muzyka: "🎵", piosenka: "🎵", samochod: "🚗", kot: "🐱", kon: "🐎", ptak: "🐦", piwo: "🍺", wino: "🍷", motyl: "🦋",
  // Swedish
  karlek: "❤️", hjarta: "❤️", kyss: "💋", tarar: "😭", grata: "😢", leende: "😊", ledsen: "😔", drom: "💭", drottning: "👑",
  flicka: "👧", pojke: "👦", doden: "💀", djavul: "😈", eld: "🔥", stjarna: "⭐", stjarnor: "⭐", hav: "🌊", regn: "🌧️",
  natt: "🌙", blomma: "🌸", blommor: "🌸", moln: "☁️", jorden: "🌍", pengar: "💰", dansa: "💃", bil: "🚗", hus: "🏠",
  katt: "🐱", fagel: "🐦", fjaril: "🦋", sno: "❄️",
  // Norwegian and Danish
  kjaerlighet: "❤️", kaerlighed: "❤️", hjerte: "❤️", kys: "💋", tarer: "😭", graede: "😢", smil: "😊", lykkelig: "😊",
  trist: "😔", drommer: "💭", dronning: "👑", konge: "👑", jente: "👧", pige: "👧", gutt: "👦", dreng: "👦", dod: "💀",
  djevel: "😈", djaevel: "😈", ild: "🔥", stjerne: "⭐", stjerner: "⭐", regnbue: "🌈", blomst: "🌸", blomster: "🌸",
  jord: "🌍", fjell: "⛰️", bjerg: "⛰️", penger: "💰", penge: "💰", hest: "🐎", fugl: "🐦", sommerfugl: "🦋", sne: "❄️",
  // Tagalog
  mahal: "❤️", pagmamahal: "❤️", puso: "❤️", halik: "💋", luha: "😭", iyak: "😢", ngiti: "😊", masaya: "😊",
  malungkot: "😔", panaginip: "💭", reyna: "👑", hari: "👑", dalaga: "👧", binata: "👦", kamatayan: "💀", demonyo: "😈",
  apoy: "🔥", buwan: "🌙", araw: "☀️", bituin: "⭐", langit: "☁️", dagat: "🌊", ulan: "🌧️", gabi: "🌙", bulaklak: "🌸",
  ulap: "☁️", bundok: "⛰️", sayaw: "💃", musika: "🎵", kanta: "🎵", kotse: "🚗", bahay: "🏠", aso: "🐶", pusa: "🐱",
  kabayo: "🐎", ibon: "🐦", serbesa: "🍺", alak: "🍷", paruparo: "🦋",
  // Indonesian and Malay
  cinta: "❤️", hati: "❤️", cium: "💋", ciuman: "💋", menangis: "😢", tangis: "😢", senyum: "😊", bahagia: "😊", sedih: "😔",
  mimpi: "💭", ratu: "👑", raja: "👑", gadis: "👧", kematian: "💀", setan: "😈", api: "🔥", bulan: "🌙", matahari: "☀️",
  bintang: "⭐", laut: "🌊", hujan: "🌧️", malam: "🌙", bunga: "🌸", awan: "☁️", dunia: "🌍", gunung: "⛰️", uang: "💰",
  menari: "💃", tarian: "💃", lagu: "🎵", mobil: "🚗", rumah: "🏠", anjing: "🐶", kucing: "🐱", kuda: "🐎", burung: "🐦",
  bir: "🍺", kupu: "🦋", pelangi: "🌈", salju: "❄️",
  // Romanian
  dragoste: "❤️", iubire: "❤️", iubesc: "❤️", inima: "❤️", inimi: "❤️", sarut: "💋", saruturi: "💋", lacrimi: "😭",
  plang: "😢", zambet: "😊", fericit: "😊", fericita: "😊", trista: "😔", visez: "💭", rege: "👑", fata: "👧", baiat: "👦",
  moarte: "💀", diavol: "😈", foc: "🔥", soare: "☀️", stea: "⭐", cer: "🌌", ploaie: "🌧️", noapte: "🌙", floare: "🌸",
  flori: "🌸", pamant: "🌍", munte: "⛰️", bani: "💰", dansez: "💃", dansam: "💃", muzica: "🎵", cantec: "🎵", inger: "😇",
  bere: "🍺", telefon: "📱", masina: "🚗", copil: "👶", pisica: "🐱", catel: "🐶", cafea: "☕", lume: "🌍", ochi: "👀",
  trandafir: "🌹", zapada: "❄️", iarna: "❄️", vara: "🌞", petrecere: "🎉", sampanie: "🍾",
  // Czech and Slovak
  laska: "❤️", srdce: "❤️", polibek: "💋", bozk: "💋", slzy: "😭", usmev: "😊", stastny: "😊", kralovna: "👑", holka: "👧",
  dievca: "👧", kluk: "👦", chlapec: "👦", smrt: "💀", dabel: "😈", diabol: "😈", ohen: "🔥", slunce: "☀️", slnko: "☀️",
  hvezda: "⭐", hvezdy: "⭐", hviezda: "⭐", hviezdy: "⭐", nebe: "🌌", dest: "🌧️", dazd: "🌧️", mesic: "🌙", mesiac: "🌙",
  kvetina: "🌸", kvety: "🌸", kvet: "🌸", svet: "🌍", penize: "💰", peniaze: "💰", tanec: "💃", tancit: "💃", tancovat: "💃",
  hudba: "🎵", pisen: "🎵", piesen: "🎵", andel: "😇", anjel: "😇", pivo: "🍺", dite: "👶", kocka: "🐱", macka: "🐱",
  kava: "☕", oci: "👀", ruze: "🌹", ruza: "🌹", snih: "❄️", sneh: "❄️", zima: "❄️", leto: "🌞", oslava: "🎉",
  // Hungarian
  szerelem: "❤️", szerelmem: "❤️", sziv: "❤️", csok: "💋", konnyek: "😭", sirok: "😢", mosoly: "😊", boldog: "😊",
  szomoru: "😔", alom: "💭", kiraly: "👑", kiralyno: "👑", lany: "👧", fiu: "👦", ordog: "😈", tuz: "🔥", csillag: "⭐",
  csillagok: "⭐", ejszaka: "🌙", virag: "🌸", viragok: "🌸", vilag: "🌍", hegy: "⛰️", penz: "💰", tanc: "💃", tancolj: "💃",
  zene: "🎵", angyal: "😇", bor: "🍷", macska: "🐱", kutya: "🐶", kave: "☕", szem: "👀", rozsa: "🌹", tenger: "🌊",
  nyar: "🌞", buli: "🎉",
  // Finnish
  rakkaus: "❤️", sydan: "❤️", suudelma: "💋", kyyneleet: "😭", itken: "😢", hymy: "😊", onnellinen: "😊", surullinen: "😔",
  unelma: "💭", kuningas: "👑", kuningatar: "👑", tytto: "👧", poika: "👦", kuolema: "💀", paholainen: "😈", aurinko: "☀️",
  tahdet: "⭐", taivas: "🌌", kuu: "🌙", kukka: "🌸", kukat: "🌸", maailma: "🌍", vuori: "⛰️", tanssi: "💃", tanssii: "💃",
  musiikki: "🎵", laulu: "🎵", enkeli: "😇", olut: "🍺", viini: "🍷", kissa: "🐱", koira: "🐶", kahvi: "☕", silmat: "👀",
  ruusu: "🌹", lumi: "❄️", talvi: "❄️", juhla: "🎉",
  // Greek
  αγαπη: "❤️", καρδια: "❤️", φιλι: "💋", δακρυα: "😭", κλαιω: "😢", χαμογελο: "😊", χαρα: "😊", λυπη: "😔", ονειρο: "💭",
  ονειρα: "💭", βασιλιας: "👑", βασιλισσα: "👑", κοριτσι: "👧", αγορι: "👦", θανατος: "💀", διαβολος: "😈", φωτια: "🔥",
  ηλιος: "☀️", αστερι: "⭐", αστερια: "⭐", ουρανος: "🌌", βροχη: "🌧️", νυχτα: "🌙", φεγγαρι: "🌙", λουλουδι: "🌸",
  λουλουδια: "🌸", κοσμος: "🌍", βουνο: "⛰️", λεφτα: "💰", χορος: "💃", χορευω: "💃", μουσικη: "🎵", τραγουδι: "🎵",
  αγγελος: "😇", μπυρα: "🍺", κρασι: "🍷", θαλασσα: "🌊", γατα: "🐱", σκυλος: "🐶", καφες: "☕", ματια: "👀",
  τριανταφυλλο: "🌹", χιονι: "❄️", καλοκαιρι: "🌞", γιορτη: "🎉",
  // Russian, as it is read without its marks: "й" as "и" and "ё" as "е"
  // ("поцелуй" is "поцелуи", "звёзды" is "звезды")
  любовь: "❤️", сердце: "❤️", поцелуи: "💋", слезы: "😭", плачу: "😢", улыбка: "😊", счастье: "😊", грусть: "😔",
  мечта: "💭", король: "👑", королева: "👑", девочка: "👧", мальчик: "👦", смерть: "💀", дьявол: "😈", огонь: "🔥",
  солнце: "☀️", звезда: "⭐", звезды: "⭐", небо: "🌌", дождь: "🌧️", ночь: "🌙", луна: "🌙", цветы: "🌸", мир: "🌍",
  горы: "⛰️", деньги: "💰", танец: "💃", танцуи: "💃", музыка: "🎵", песня: "🎵", ангел: "😇", пиво: "🍺", вино: "🍷",
  водка: "🍸", море: "🌊", телефон: "📱", машина: "🚗", ребенок: "👶", кошка: "🐱", собака: "🐶", кофе: "☕", глаза: "👀",
  роза: "🌹", снег: "❄️", зима: "❄️", лето: "🌞", праздник: "🎉",
  // Ukrainian
  кохання: "❤️", серце: "❤️", поцілунок: "💋", сльози: "😭", усмішка: "😊", щастя: "😊", мрія: "💭", дівчина: "👧",
  хлопець: "👦", диявол: "😈", вогонь: "🔥", сонце: "☀️", зірка: "⭐", зірки: "⭐", дощ: "🌧️", ніч: "🌙", місяць: "🌙",
  квіти: "🌸", світ: "🌍", гроші: "💰", танцюи: "💃", музика: "🎵", пісня: "🎵", янгол: "😇", кава: "☕", очі: "👀",
  сніг: "❄️", літо: "🌞", свято: "🎉", кіт: "🐱",
  // Croatian, Serbian and Bosnian
  ljubav: "❤️", ljubavi: "❤️", srce: "❤️", srca: "❤️", poljubac: "💋", suze: "😭", osmijeh: "😊", sretan: "😊",
  tuzan: "😔", kralj: "👑", kraljica: "👑", djevojka: "👧", djecak: "👦", vrag: "😈", vatra: "🔥", sunce: "☀️",
  zvijezda: "⭐", zvijezde: "⭐", kisa: "🌧️", mjesec: "🌙", cvijece: "🌸", svijet: "🌍", planina: "⛰️", novac: "💰",
  ples: "💃", plesati: "💃", glazba: "🎵", muzika: "🎵", pjesma: "🎵", andjeo: "😇", snijeg: "❄️", ljeto: "🌞", zabava: "🎉",
};

/** Words whose emoji is for grown-ups only: none of them in safe mode. */
const GROWN_UP = new Set([
  "sex", "sexy", "drugs", "pill", "pills", "gun", "knife", "bomb", "drunk", "drink", "drinking", "wine", "beer",
  "champagne", "whiskey", "smoke", "smoking", "poison", "kiss", "kisses", "devil", "skull", "dead", "die", "dying",
  "death", "hell", "jail", "prison", "war", "fight", "fighting",
  // Spanish words
  "beso", "besame", "muerte", "diablo",
  // Spanish drinks
  "tequila", "cerveza", "vino",
  // French words
  "bisou", "mort", "diable",
  // French drinks
  "vin", "biere",
  // Portuguese words
  "beijo", "morte", "diabo", "cerveja", "vinho",
  // German words
  "kuss", "tod", "teufel", "bier", "wein",
  // Italian words
  "bacio", "diavolo", "birra",
  // Dutch
  "kus", "dood", "duivel", "wijn",
  // Turkish
  "opucuk", "olum", "seytan", "bira", "sarap",
  // Polish
  "pocalunek", "smierc", "diabel", "piwo", "wino",
  // Swedish
  "kyss", "doden", "djavul",
  // Norwegian and Danish
  "kys", "dod", "djevel", "djaevel",
  // Tagalog
  "halik", "kamatayan", "demonyo", "serbesa", "alak",
  // Indonesian and Malay
  "cium", "ciuman", "kematian", "setan", "bir",
  // Romanian
  "sarut", "saruturi", "moarte", "diavol", "bere", "sampanie",
  // Czech and Slovak
  "polibek", "bozk", "smrt", "dabel", "diabol", "pivo",
  // Hungarian
  "csok", "ordog", "bor",
  // Finnish
  "suudelma", "kuolema", "paholainen", "olut", "viini",
  // Greek
  "φιλι", "θανατος", "διαβολος", "μπυρα", "κρασι",
  // Russian
  "поцелуи", "смерть", "дьявол", "пиво", "вино", "водка",
  // Ukrainian
  "поцілунок", "диявол",
  // Croatian, Serbian and Bosnian
  "poljubac", "vrag",
]);

/** The emoji for `word`, or null when it has none. Case, the marks around a
 * word ("fire!", "(love)"), accents ("piñata", "yıldız"), and a plural ("roses",
 * "cherries", "peaches") or "-in'" ending do not matter.
 * In `safe` mode, words for grown-ups have none. */
export function emojiFor(word: string, safe = false): string | null {
  const plain = word
    .toLowerCase()
    // "piñata" and "fiancé" are looked up as "pinata" and "fiance".
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    // Letters read as plain ones that carry no separate mark: Turkish "ı",
    // Polish "ł", Danish and Norwegian "ø" and "æ", German "ß" (older
    // lyrics write "Kuß" for "Kuss"; a capital "ẞ" is "ß" by now), and
    // the "đ" of Croatian, Serbian and Bosnian, written "dj" without it.
    .replace(/ı/g, "i")
    .replace(/đ/g, "dj")
    .replace(/ß/g, "ss")
    .replace(/ł/g, "l")
    .replace(/ø/g, "o")
    .replace(/æ/g, "ae")
    .replace(/[’']/g, "'")
    .replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}']+$/gu, "")
    .replace(/'s$/, "")
    .replace(/in'$/, "ing");
  if (!plain) return null;
  const own = (key: string) =>
    Object.prototype.hasOwnProperty.call(EMOJI, key) && !(safe && GROWN_UP.has(key)) ? EMOJI[key] : null;
  const exact = own(plain);
  if (exact || plain.length <= 3 || !plain.endsWith("s")) return exact;
  // "roses", then "cherries" and "skies", then "peaches" and "buses".
  return (
    own(plain.slice(0, -1)) ??
    (plain.endsWith("ies") ? own(`${plain.slice(0, -3)}y`) : null) ??
    (plain.endsWith("es") ? own(plain.slice(0, -2)) : null)
  );
}

/** One piece of a line: a word with its emoji (or none), or the spaces between words. */
export interface LinePiece {
  text: string;
  emoji: string | null;
}

/**
 * A line cut into its words and the spaces between them, each word with
 * its emoji. Joined back together, the pieces are the line as it was.
 */
export function withEmojis(line: string, safe = false): LinePiece[] {
  return (line.match(/\s+|\S+/g) ?? []).map((text) => ({
    text,
    emoji: /\s/.test(text[0]) ? null : emojiFor(text, safe),
  }));
}
