import { describe, expect, it } from "vitest";
import { emojiFor, withEmojis } from "./emoji";

describe("emojiFor", () => {
  it("gives a word its emoji, whatever its case and the marks around it", () => {
    expect(emojiFor("fire")).toBe("🔥");
    expect(emojiFor("FIRE!")).toBe("🔥");
    expect(emojiFor("(love)")).toBe("❤️");
    expect(emojiFor("diamonds,")).toBe("💎");
  });

  it("knows a plain plural, a possessive and a dropped g", () => {
    expect(emojiFor("roses")).toBe("🌹");
    expect(emojiFor("moons")).toBe("🌙");
    expect(emojiFor("baby's")).toBe("👶");
    expect(emojiFor("dancin'")).toBe("💃");
    expect(emojiFor("runnin’")).toBe("🏃");
  });

  it("looks past accents", () => {
    expect(emojiFor("piñata")).toBe(emojiFor("pinata"));
    expect(emojiFor("Fiancé")).toBe(emojiFor("fiance"));
    expect(emojiFor("pinata")).not.toBeNull();
  });

  it("knows plurals in -ies and -es", () => {
    expect(emojiFor("cherries")).toBe(emojiFor("cherry"));
    expect(emojiFor("skies")).toBe(emojiFor("sky"));
    expect(emojiFor("Peaches!")).toBe(emojiFor("peach"));
    expect(emojiFor("buses")).toBe(emojiFor("bus"));
    expect(emojiFor("cherry")).not.toBeNull();
    expect(emojiFor("sky")).not.toBeNull();
    expect(emojiFor("ies")).toBeNull();
    expect(emojiFor("goes")).toBeNull();
  });

  it("leaves everything else alone", () => {
    for (const word of ["the", "and", "constructor", "toString", "__proto__", "", "!!", "no", "up", "time", "is"]) {
      expect(emojiFor(word)).toBeNull();
    }
  });

  it("gives grown-up words none in safe mode, and keeps the rest", () => {
    for (const word of ["sex", "Sexy", "drugs", "guns", "beer!", "kisses"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
    expect(emojiFor("fire", true)).toBe("🔥");
    expect(emojiFor("roses", true)).toBe("🌹");
  });

  it("knows sports", () => {
    for (const [word, emoji] of Object.entries({"football": "⚽", "soccer": "⚽", "basketball": "🏀", "baseball": "⚾", "tennis": "🎾", "golf": "⛳", "hockey": "🏒", "boxing": "🥊", "boxer": "🥊", "skateboard": "🛹", "skate": "🛹", "skating": "⛸️", "ski": "⛷️", "skiing": "⛷️", "surf": "🏄", "surfing": "🏄", "swim": "🏊", "swimming": "🏊", "medal": "🏅", "trophy": "🏆", "goal": "🥅", "touchdown": "🏈", "bowling": "🎳", "volleyball": "🏐", "olympics": "🏅", "marathon": "🏃", "gym": "🏋️", "workout": "🏋️", "yoga": "🧘", "karate": "🥋"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows weather and seasons", () => {
    for (const [word, emoji] of Object.entries({"summer": "🌞", "winter": "❄️", "spring": "🌱", "autumn": "🍂", "tornado": "🌪️", "hurricane": "🌀", "fog": "🌫️", "foggy": "🌫️", "rainy": "🌧️", "umbrella": "☂️", "snowflake": "❄️", "snowman": "⛄", "sunrise": "🌅", "thunderstorm": "⛈️", "hail": "🌨️", "breeze": "🌬️", "cloudy": "☁️", "sunlight": "☀️", "moonlight": "🌙", "volcano": "🌋", "flood": "🌊", "desert": "🏜️", "weather": "🌦️", "rainfall": "🌧️", "snowing": "🌨️", "windy": "🌬️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows getting around", () => {
    for (const [word, emoji] of Object.entries({"bus": "🚌", "taxi": "🚕", "cab": "🚕", "truck": "🚚", "subway": "🚇", "tram": "🚊", "helicopter": "🚁", "motorcycle": "🏍️", "motorbike": "🏍️", "scooter": "🛴", "airplane": "✈️", "airport": "🛫", "sailing": "⛵", "sail": "⛵", "canoe": "🛶", "ambulance": "🚑", "police": "🚓", "tractor": "🚜", "limousine": "🚘", "limo": "🚘", "racecar": "🏎️", "fuel": "⛽", "parachute": "🪂", "ufo": "🛸", "spaceship": "🚀", "anchor": "⚓"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more animals", () => {
    for (const [word, emoji] of Object.entries({"puppy": "🐶", "kitten": "🐱", "kitty": "🐱", "mouse": "🐭", "rabbit": "🐰", "fox": "🦊", "panda": "🐼", "koala": "🐨", "elephant": "🐘", "giraffe": "🦒", "zebra": "🦓", "dolphin": "🐬", "whale": "🐳", "octopus": "🐙", "turtle": "🐢", "frog": "🐸", "owl": "🦉", "eagle": "🦅", "dove": "🕊️", "crow": "🐦‍⬛", "raven": "🐦‍⬛", "unicorn": "🦄", "dragon": "🐉", "dinosaur": "🦖", "penguin": "🐧", "pig": "🐷", "cow": "🐮", "chicken": "🐔", "duck": "🦆", "deer": "🦌", "squirrel": "🐿️", "bat": "🦇", "ant": "🐜", "snail": "🐌", "parrot": "🦜", "peacock": "🦚", "flamingo": "🦩", "jellyfish": "🪼", "crab": "🦀", "lobster": "🦞"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more food", () => {
    for (const [word, emoji] of Object.entries({"burger": "🍔", "fries": "🍟", "hotdog": "🌭", "taco": "🌮", "burrito": "🌯", "sushi": "🍣", "noodles": "🍜", "ramen": "🍜", "rice": "🍚", "pasta": "🍝", "spaghetti": "🍝", "sandwich": "🥪", "salad": "🥗", "soup": "🍲", "egg": "🥚", "eggs": "🥚", "cheese": "🧀", "chocolate": "🍫", "popcorn": "🍿", "donut": "🍩", "doughnut": "🍩", "pie": "🥧", "cupcake": "🧁", "lollipop": "🍭", "banana": "🍌", "grapes": "🍇", "watermelon": "🍉", "pineapple": "🍍", "mango": "🥭", "coconut": "🥥", "avocado": "🥑", "orange": "🍊", "blueberry": "🫐", "pancake": "🥞", "waffle": "🧇", "juice": "🧃", "soda": "🥤", "smoothie": "🥤"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more feelings", () => {
    for (const [word, emoji] of Object.entries({"excited": "🤩", "nervous": "😬", "shy": "😳", "bored": "🥱", "tired": "😴", "jealous": "😒", "peace": "☮️", "peaceful": "😌", "hope": "🤞", "wish": "🌠", "proud": "😤", "surprised": "😮", "shocked": "😱", "confused": "😕", "embarrassed": "😳", "thankful": "🙏", "grateful": "🙏", "joy": "😁", "lol": "😂", "hug": "🤗", "hugs": "🤗", "wink": "😉", "cheers": "🥂", "sigh": "😮‍💨", "yawn": "🥱", "scream": "😱", "screaming": "😱", "heartbeat": "💓", "crush": "😍", "beautiful": "😍", "gorgeous": "😍", "worried": "😟", "anxious": "😰", "relaxed": "😌", "hungry": "😋", "yummy": "😋", "silly": "🤪", "awkward": "😅", "brave": "🦁"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows colours", () => {
    for (const [word, emoji] of Object.entries({"red": "🔴", "blue": "🔵", "green": "🟢", "yellow": "🟡", "purple": "🟣", "pink": "🩷", "grey": "🩶", "gray": "🩶", "violet": "🟣", "crimson": "🔴", "scarlet": "🔴", "turquoise": "🩵", "indigo": "🟣", "lavender": "💜", "neon": "🌈", "silver": "🥈", "golden": "🌟", "colours": "🎨", "colors": "🎨", "paint": "🎨"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows days and holidays", () => {
    for (const [word, emoji] of Object.entries({"evening": "🌆", "afternoon": "🌤️", "weekend": "🎉", "monday": "📅", "tuesday": "📅", "wednesday": "📅", "thursday": "📅", "friday": "🎉", "saturday": "🎉", "sunday": "☀️", "calendar": "📅", "christmas": "🎄", "xmas": "🎄", "halloween": "🎃", "valentine": "💝", "thanksgiving": "🦃", "easter": "🐣", "holiday": "🏖️", "vacation": "🏝️", "anniversary": "💐", "wedding": "💒", "graduation": "🎓", "hourglass": "⏳", "tomorrow": "⏩", "yesterday": "⏪", "fireworks": "🎆"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows space", () => {
    for (const [word, emoji] of Object.entries({"galaxy": "🌌", "universe": "🌌", "astronaut": "🧑‍🚀", "comet": "☄️", "meteor": "☄️", "satellite": "🛰️", "telescope": "🔭", "orbit": "🪐", "saturn": "🪐", "mars": "🔴", "jupiter": "🪐", "venus": "♀️", "cosmos": "🌌", "cosmic": "🌌", "starlight": "✨", "stardust": "✨", "eclipse": "🌑", "gravity": "🍎"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows plants", () => {
    for (const [word, emoji] of Object.entries({"sunflower": "🌻", "tulip": "🌷", "daisy": "🌼", "lily": "🪷", "lotus": "🪷", "blossom": "🌸", "cactus": "🌵", "palm": "🌴", "forest": "🌲", "jungle": "🌴", "grass": "🌱", "seed": "🌱", "seeds": "🌱", "mushroom": "🍄", "clover": "🍀", "bouquet": "💐", "petal": "🌸", "petals": "🌸", "vine": "🌿", "herb": "🌿", "maple": "🍁", "oak": "🌳", "bloom": "🌸", "blooming": "🌸"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows clothes", () => {
    for (const [word, emoji] of Object.entries({"shirt": "👕", "tshirt": "👕", "jeans": "👖", "jacket": "🧥", "coat": "🧥", "hoodie": "🧥", "hat": "🎩", "cap": "🧢", "scarf": "🧣", "gloves": "🧤", "socks": "🧦", "boots": "👢", "heels": "👠", "lipstick": "💄", "makeup": "💄", "perfume": "🌸", "necklace": "📿", "earrings": "💎", "bracelet": "📿", "watches": "⌚", "sunglasses": "🕶️", "bikini": "👙", "suit": "🤵", "tie": "👔", "uniform": "👮", "backpack": "🎒", "purse": "👛", "wallet": "👛", "jewelry": "💎", "jewellery": "💎"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows phones and computers", () => {
    for (const [word, emoji] of Object.entries({"laptop": "💻", "computer": "💻", "internet": "🌐", "online": "🌐", "wifi": "📶", "texting": "💬", "message": "💬", "messages": "💬", "email": "📧", "selfie": "🤳", "battery": "🔋", "robot": "🤖", "keyboard": "⌨️", "printer": "🖨️", "speaker": "🔊", "volume": "🔊", "notification": "🔔", "download": "📥", "upload": "📤", "password": "🔑"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows places", () => {
    for (const [word, emoji] of Object.entries({"paris": "🗼", "london": "💂", "tokyo": "🗼", "japan": "🗾", "hollywood": "🎬", "vegas": "🎰", "texas": "🤠", "california": "🌴", "miami": "🌴", "hawaii": "🌺", "africa": "🌍", "europe": "🌍", "asia": "🌏", "rome": "🏛️", "venice": "🛶", "alaska": "🏔️", "island": "🏝️", "castle": "🏰", "palace": "🏰", "bridge": "🌉", "tower": "🗼", "stadium": "🏟️", "museum": "🏛️", "hotel": "🏨", "bank": "🏦", "farm": "🚜", "village": "🏘️", "downtown": "🏙️", "neighborhood": "🏘️", "neighbourhood": "🏘️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("shows the Statue of Liberty for America, not a flag Windows draws as letters", () => {
    expect(emojiFor("America")).toBe("🗽");
  });

  it("knows more music", () => {
    for (const [word, emoji] of Object.entries({"violin": "🎻", "trumpet": "🎺", "saxophone": "🎷", "sax": "🎷", "bass": "🎸", "concert": "🎤", "album": "💿", "vinyl": "💿", "playlist": "🎶", "chorus": "🎶", "lyrics": "📝", "dj": "🎧", "disco": "🪩", "remix": "🎛️", "studio": "🎙️", "tune": "🎵", "tunes": "🎵", "harmony": "🎶", "orchestra": "🎻", "rap": "🎤", "rapper": "🎤", "rock": "🤘", "jazz": "🎷"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows home", () => {
    for (const [word, emoji] of Object.entries({"bed": "🛏️", "bedroom": "🛏️", "pillow": "🛏️", "couch": "🛋️", "sofa": "🛋️", "window": "🪟", "windows": "🪟", "kitchen": "🍳", "mirror": "🪞", "mirrors": "🪞", "shower": "🚿", "bath": "🛁", "bathtub": "🛁", "chair": "🪑", "lamp": "💡", "backyard": "🏡", "broom": "🧹"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows school", () => {
    for (const [word, emoji] of Object.entries({"teacher": "🧑‍🏫", "homework": "📝", "pencil": "✏️", "pen": "🖊️", "exam": "📝", "graduate": "🎓", "college": "🎓", "math": "➗", "lesson": "📚", "lessons": "📚", "books": "📚", "library": "📚", "paper": "📄", "notebook": "📓", "classroom": "🏫"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows fantasy", () => {
    for (const [word, emoji] of Object.entries({"dragons": "🐉", "wizard": "🧙", "fairy": "🧚", "fairytale": "🧚", "sword": "🗡️", "mermaid": "🧜", "vampire": "🧛", "zombie": "🧟", "zombies": "🧟", "witch": "🧙", "wand": "🪄", "potion": "🧪", "genie": "🧞", "monster": "👹", "monsters": "👹", "spell": "🪄"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows jobs", () => {
    for (const [word, emoji] of Object.entries({"doctor": "🧑‍⚕️", "nurse": "🧑‍⚕️", "cop": "👮", "cops": "👮", "firefighter": "🧑‍🚒", "chef": "🧑‍🍳", "farmer": "🧑‍🌾", "pilot": "🧑‍✈️", "soldier": "🪖", "soldiers": "🪖", "painter": "🧑‍🎨", "office": "🏢", "judge": "🧑‍⚖️", "lawyer": "⚖️", "scientist": "🧑‍🔬", "mechanic": "🧑‍🔧"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows games and toys", () => {
    for (const [word, emoji] of Object.entries({"dice": "🎲", "cards": "🃏", "chess": "♟️", "puzzle": "🧩", "puzzles": "🧩", "kite": "🪁", "toy": "🧸", "toys": "🧸", "teddy": "🧸", "balloon": "🎈", "balloons": "🎈", "yoyo": "🪀", "joker": "🃏", "controller": "🎮", "darts": "🎯", "target": "🎯"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows tools", () => {
    for (const [word, emoji] of Object.entries({"hammer": "🔨", "wrench": "🔧", "screw": "🔩", "nails": "💅", "ladder": "🪜", "shovel": "⛏️", "axe": "🪓", "magnet": "🧲", "rope": "🪢", "toolbox": "🧰", "scissors": "✂️", "bucket": "🪣", "brush": "🖌️", "plug": "🔌", "bulb": "💡", "flashlight": "🔦", "compass": "🧭"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows sea and wings", () => {
    for (const [word, emoji] of Object.entries({"sharks": "🦈", "shell": "🐚", "seashell": "🐚", "seashells": "🐚", "coral": "🪸", "sailor": "⚓", "sailors": "⚓", "lighthouse": "🗼", "mermaids": "🧜", "doves": "🕊️", "swan": "🦢", "swans": "🦢", "bees": "🐝", "ants": "🐜", "ladybug": "🐞", "firefly": "✨", "fireflies": "✨"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows family", () => {
    for (const [word, emoji] of Object.entries({"mom": "👩", "mama": "👩", "mommy": "👩", "mother": "👩", "dad": "👨", "daddy": "👨", "papa": "👨", "father": "👨", "brother": "👦", "brothers": "👦", "sister": "👧", "sisters": "👧", "family": "👨‍👩‍👧", "grandma": "👵", "grandmother": "👵", "grandpa": "👴", "grandfather": "👴", "daughter": "👧", "cousin": "🧑", "twins": "👯", "kids": "🧒", "children": "🧒"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows weddings", () => {
    for (const [word, emoji] of Object.entries({"bride": "👰", "groom": "🤵", "marry": "💍", "married": "💍", "marriage": "💍", "vow": "💍", "vows": "💍", "honeymoon": "🏝️", "fiance": "💍", "engaged": "💍", "proposal": "💍"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows gems", () => {
    for (const [word, emoji] of Object.entries({"ruby": "💎", "emerald": "💎", "sapphire": "💎", "pearl": "🦪", "pearls": "🦪", "crystal": "🔮", "crystals": "🔮", "jewel": "💎", "jewels": "💎", "gem": "💎", "gems": "💎", "treasure": "💰"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows outdoors", () => {
    for (const [word, emoji] of Object.entries({"rivers": "🏞️", "woods": "🌲", "canyon": "🏜️", "valley": "🏞️", "waterfall": "💦", "cave": "🕳️", "lake": "🏞️", "hill": "⛰️", "hills": "⛰️", "meadow": "🌼"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows landmarks", () => {
    for (const [word, emoji] of Object.entries({"broadway": "🎭", "egypt": "🐫", "pyramid": "🔺", "pyramids": "🔺", "temple": "🛕"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows messages", () => {
    for (const [word, emoji] of Object.entries({"text": "💬", "texts": "💬", "dm": "📩", "inbox": "📥", "offline": "📴"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows vegetables", () => {
    for (const [word, emoji] of Object.entries({"carrot": "🥕", "potato": "🥔", "tomato": "🍅", "corn": "🌽", "pumpkin": "🎃", "onion": "🧅", "garlic": "🧄", "pepper": "🌶️", "cucumber": "🥒", "broccoli": "🥦", "lettuce": "🥬", "beans": "🫘", "peas": "🫛"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows science", () => {
    for (const [word, emoji] of Object.entries({"science": "🔬", "microscope": "🔬", "chemistry": "🧪", "experiment": "🧪", "laboratory": "🧪", "lab": "🧪", "atom": "⚛️", "dna": "🧬", "electric": "⚡", "electricity": "⚡"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows mail", () => {
    for (const [word, emoji] of Object.entries({"envelope": "✉️", "mailbox": "📫", "package": "📦", "parcel": "📦", "postman": "📮"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows small creatures", () => {
    for (const [word, emoji] of Object.entries({"sheep": "🐑", "lamb": "🐑", "rooster": "🐓", "worm": "🪱", "bug": "🐛", "caterpillar": "🐛", "robin": "🐦", "hamster": "🐹"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows coins", () => {
    for (const [word, emoji] of Object.entries({"coin": "🪙", "cents": "🪙", "penny": "🪙", "nickel": "🪙", "piggy": "🐷", "jackpot": "💰"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows lights", () => {
    for (const [word, emoji] of Object.entries({"lantern": "🏮", "torch": "🔦", "spotlight": "🔦", "firework": "🎆", "sparkler": "🎇", "glow": "✨"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more body", () => {
    for (const [word, emoji] of Object.entries({"foot": "🦶", "nose": "👃", "ear": "👂", "tooth": "🦷", "teeth": "🦷", "bone": "🦴", "fist": "✊", "finger": "👆"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows instruments", () => {
    for (const [word, emoji] of Object.entries({"flute": "🪈", "microphone": "🎤", "banjo": "🪕", "accordion": "🪗", "cassette": "📼", "stereo": "📻", "record": "💿"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows star signs", () => {
    for (const [word, emoji] of Object.entries({"aries": "♈", "taurus": "♉", "gemini": "♊", "virgo": "♍", "libra": "♎", "scorpio": "♏", "sagittarius": "♐", "capricorn": "♑", "aquarius": "♒", "pisces": "♓", "zodiac": "♈", "horoscope": "🔮"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows circus", () => {
    for (const [word, emoji] of Object.entries({"circus": "🎪", "clown": "🤡", "juggle": "🤹", "juggler": "🤹", "acrobat": "🤸", "magician": "🪄", "carnival": "🎡", "ferris": "🎡"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows camping", () => {
    for (const [word, emoji] of Object.entries({"camping": "⛺", "camp": "⛺", "tent": "⛺", "campfire": "🔥", "hike": "🥾", "hiking": "🥾", "trail": "🥾", "cabin": "🛖"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows sand and snow", () => {
    for (const [word, emoji] of Object.entries({"sand": "🏖️", "sunscreen": "🧴", "tide": "🌊", "sled": "🛷", "mittens": "🧤", "icicle": "🧊", "blizzard": "🌨️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows celebrations", () => {
    for (const [word, emoji] of Object.entries({"confetti": "🎊", "celebrate": "🎉", "celebration": "🎉", "pinata": "🪅", "fiesta": "🎉"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows spooky", () => {
    for (const [word, emoji] of Object.entries({"spooky": "👻", "haunted": "👻", "costume": "🎭", "mask": "🎭"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows the west", () => {
    for (const [word, emoji] of Object.entries({"cowboy": "🤠", "cowgirl": "🤠", "rodeo": "🐎", "ranch": "🐄", "saddle": "🐎", "lasso": "🤠", "sheriff": "🤠"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows times of day", () => {
    for (const [word, emoji] of Object.entries({"dawn": "🌅", "dusk": "🌆", "twilight": "🌆", "noon": "☀️", "daylight": "☀️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows breakfast and bakery", () => {
    for (const [word, emoji] of Object.entries({"bakery": "🥐", "croissant": "🥐", "bagel": "🥯", "pretzel": "🥨", "dumpling": "🥟", "cereal": "🥣", "steak": "🥩", "bacon": "🥓", "butter": "🧈", "cafe": "☕", "jalapeno": "🌶️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows bath time", () => {
    for (const [word, emoji] of Object.entries({"soap": "🧼", "towel": "🧺", "toothbrush": "🪥", "bubble": "🫧", "bubbles": "🫧", "comb": "🪮"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows bedtime", () => {
    for (const [word, emoji] of Object.entries({"blanket": "🛌", "mattress": "🛏️", "lullaby": "🎶", "bedtime": "🛌", "nap": "😴", "snore": "😴", "nightmare": "😱"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows desk", () => {
    for (const [word, emoji] of Object.entries({"glue": "🧴", "crayon": "🖍️", "ruler": "📏", "paperclip": "📎", "diary": "📔", "journal": "📓", "poem": "📜", "poetry": "📜"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows rescue", () => {
    for (const [word, emoji] of Object.entries({"firetruck": "🚒", "siren": "🚨", "bandage": "🩹", "fireman": "🧑‍🚒", "helmet": "⛑️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows shapes", () => {
    for (const [word, emoji] of Object.entries({"circle": "⭕", "square": "🟥", "triangle": "🔺", "cube": "🧊", "spiral": "🌀", "zigzag": "〰️", "dots": "⚫"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows kinds of music", () => {
    for (const [word, emoji] of Object.entries({"blues": "🎷", "reggae": "🎶", "hiphop": "🎤", "opera": "🎭", "choir": "🎶", "band": "🎸", "karaoke": "🎤", "ballad": "🎶"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows dances", () => {
    for (const [word, emoji] of Object.entries({"ballet": "🩰", "ballerina": "🩰", "tango": "💃", "salsa": "💃", "waltz": "💃", "breakdance": "🕺", "dancefloor": "🪩"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows drinks", () => {
    for (const [word, emoji] of Object.entries({"cocoa": "☕", "milkshake": "🥤", "boba": "🧋", "cola": "🥤"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows hobbies", () => {
    for (const [word, emoji] of Object.entries({"painting": "🎨", "drawing": "✏️", "knitting": "🧶", "gardening": "🌱", "fishing": "🎣", "cooking": "🍳", "baking": "🧁", "reading": "📖", "photography": "📷", "sewing": "🧵"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows tender words", () => {
    for (const [word, emoji] of Object.entries({"cuddle": "🤗", "romance": "💕", "romantic": "💕", "sweetheart": "💕", "darling": "💕", "sleepy": "😴", "dizzy": "😵‍💫"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows getting ready", () => {
    for (const [word, emoji] of Object.entries({"haircut": "💇", "shampoo": "🧴", "lotion": "🧴", "glitter": "✨"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more fantasy", () => {
    for (const [word, emoji] of Object.entries({"elf": "🧝", "troll": "🧌", "ogre": "👹", "phoenix": "🐦‍🔥"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more sea", () => {
    for (const [word, emoji] of Object.entries({"seal": "🦭", "starfish": "⭐", "squid": "🦑", "shrimp": "🦐"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows screens", () => {
    for (const [word, emoji] of Object.entries({"charger": "🔌", "screen": "🖥️", "emoji": "😀", "video": "📹", "app": "📱"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows tumbling and wrestling", () => {
    for (const [word, emoji] of Object.entries({"wrestling": "🤼", "wrestler": "🤼", "wrestle": "🤼", "cartwheel": "🤸", "somersault": "🤸", "gymnast": "🤸", "gymnastics": "🤸", "acrobatics": "🤸", "trampoline": "🤸", "handball": "🤾", "juggling": "🤹"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows wild animals", () => {
    for (const [word, emoji] of Object.entries({"kangaroo": "🦘", "sloth": "🦥", "otter": "🦦", "hedgehog": "🦔", "beaver": "🦫", "bison": "🦬", "llama": "🦙", "hippo": "🦛", "rhino": "🦏", "gorilla": "🦍", "orangutan": "🦧", "skunk": "🦨", "raccoon": "🦝", "chipmunk": "🐿️", "camel": "🐫", "dodo": "🦤", "mammoth": "🦣", "walrus": "🦭", "moose": "🫎", "donkey": "🫏", "boar": "🐗"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows creepy crawlies", () => {
    for (const [word, emoji] of Object.entries({"beetle": "🪲", "mosquito": "🦟", "scorpion": "🦂"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more sports", () => {
    for (const [word, emoji] of Object.entries({"judo": "🥋", "rugby": "🏉", "badminton": "🏸", "archery": "🏹", "rowing": "🚣", "snowboard": "🏂", "sledding": "🛷"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows pantry", () => {
    for (const [word, emoji] of Object.entries({"stew": "🍲", "curry": "🍛", "peanut": "🥜", "chestnut": "🌰", "kiwi": "🥝", "olive": "🫒", "chili": "🌶️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows boats and wheels", () => {
    for (const [word, emoji] of Object.entries({"sailboat": "⛵", "kayak": "🛶", "ferry": "⛴️", "bicycle": "🚲", "van": "🚐"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more weather", () => {
    for (const [word, emoji] of Object.entries({"drizzle": "🌦️", "cyclone": "🌀", "typhoon": "🌀", "monsoon": "🌧️", "sleet": "🌨️", "hailstorm": "🌨️", "frost": "❄️", "snowfall": "🌨️", "raindrop": "💧", "puddle": "💧", "heatwave": "🥵", "overcast": "☁️", "mist": "🌫️", "misty": "🌫️", "stormy": "⛈️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows toys", () => {
    for (const [word, emoji] of Object.entries({"doll": "🪆", "boomerang": "🪃", "frisbee": "🥏", "lego": "🧱"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives a word with no emoji of its own nothing rather than a near miss", () => {
    // There is no submarine; a diving mask is not one.
    expect(emojiFor("submarine")).toBeNull();
  });

  it("knows more jobs", () => {
    for (const [word, emoji] of Object.entries({"detective": "🕵️", "artist": "🧑‍🎨", "singer": "🧑‍🎤", "plumber": "🔧", "builder": "👷", "ninja": "🥷", "baker": "🧑‍🍳", "fisherman": "🎣", "lifeguard": "🛟", "mailman": "📬"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more buildings", () => {
    for (const [word, emoji] of Object.entries({"mosque": "🕌", "factory": "🏭", "hut": "🛖", "skyscraper": "🏙️", "motel": "🏨"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows more clothes", () => {
    for (const [word, emoji] of Object.entries({"sandals": "👡", "swimsuit": "🩱", "handbag": "👜", "kimono": "👘", "sari": "🥻"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows spanish feelings", () => {
    for (const [word, emoji] of Object.entries({"amor": "❤️", "corazon": "❤️", "beso": "💋", "besame": "💋", "lagrima": "😢", "llorar": "😢", "sonrisa": "😊", "feliz": "😊", "triste": "😔", "sueno": "💭", "dios": "🙏", "reina": "👑", "rey": "👑", "chica": "👧", "chico": "👦", "nena": "👧", "muerte": "💀", "diablo": "😈"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives spanish words for grown-ups no emoji in safe mode", () => {
    for (const word of ["beso", "besame", "muerte", "diablo"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads Spanish as it is written, with its accents, plurals and ñ", () => {
    expect(emojiFor("Corazón")).toBe("❤️");
    expect(emojiFor("lágrimas")).toBe("😢");
    expect(emojiFor("sueño")).toBe("💭");
    expect(emojiFor("corazones")).toBe("❤️");
  });

  it("knows spanish nature", () => {
    for (const [word, emoji] of Object.entries({"fuego": "🔥", "luna": "🌙", "sol": "☀️", "estrella": "⭐", "cielo": "🌌", "mar": "🌊", "playa": "🏖️", "lluvia": "🌧️", "noche": "🌙", "flor": "🌸", "rosa": "🌹", "arcoiris": "🌈", "nube": "☁️", "viento": "🌬️", "tierra": "🌍", "montana": "⛰️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("knows spanish things", () => {
    for (const [word, emoji] of Object.entries({"oro": "🥇", "diamante": "💎", "dinero": "💰", "plata": "💰", "baile": "💃", "bailar": "💃", "bailando": "💃", "musica": "🎵", "cancion": "🎵", "guitarra": "🎸", "carro": "🚗", "coche": "🚗", "moto": "🏍️", "avion": "✈️", "casa": "🏠", "telefono": "📱", "gato": "🐱", "perro": "🐶", "caballo": "🐎", "pajaro": "🐦", "tequila": "🥃", "cerveza": "🍺", "vino": "🍷"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives spanish drinks for grown-ups no emoji in safe mode", () => {
    for (const word of ["tequila", "cerveza", "vino"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("knows french feelings and nature", () => {
    for (const [word, emoji] of Object.entries({"amour": "❤️", "coeur": "❤️", "cœur": "❤️", "bisou": "💋", "larme": "😢", "pleurer": "😢", "sourire": "😊", "heureux": "😊", "reve": "💭", "reine": "👑", "roi": "👑", "fille": "👧", "garcon": "👦", "mort": "💀", "diable": "😈", "feu": "🔥", "lune": "🌙", "soleil": "☀️", "etoile": "⭐", "ciel": "🌌", "mer": "🌊", "plage": "🏖️", "pluie": "🌧️", "nuit": "🌙", "fleur": "🌸", "nuage": "☁️", "terre": "🌍", "montagne": "⛰️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives french words for grown-ups no emoji in safe mode", () => {
    for (const word of ["bisou", "mort", "diable"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads French as it is written, with its accents and œ", () => {
    expect(emojiFor("Cœur")).toBe("❤️");
    expect(emojiFor("étoiles")).toBe("⭐");
    expect(emojiFor("rêve")).toBe("💭");
    expect(emojiFor("garçon")).toBe("👦");
  });

  it("knows french things", () => {
    for (const [word, emoji] of Object.entries({"argent": "💰", "danse": "💃", "danser": "💃", "musique": "🎵", "chanson": "🎵", "voiture": "🚗", "maison": "🏠", "chien": "🐶", "cheval": "🐎", "oiseau": "🐦", "vin": "🍷", "biere": "🍺"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives french drinks for grown-ups no emoji in safe mode", () => {
    for (const word of ["vin", "biere"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("knows portuguese", () => {
    for (const [word, emoji] of Object.entries({"coracao": "❤️", "beijo": "💋", "chorar": "😢", "sorriso": "😊", "sonho": "💭", "rainha": "👑", "rei": "👑", "menina": "👧", "menino": "👦", "morte": "💀", "diabo": "😈", "fogo": "🔥", "lua": "🌙", "estrela": "⭐", "ceu": "🌌", "praia": "🏖️", "chuva": "🌧️", "noite": "🌙", "nuvem": "☁️", "vento": "🌬️", "terra": "🌍", "montanha": "⛰️", "dinheiro": "💰", "danca": "💃", "dancar": "💃", "cancao": "🎵", "cachorro": "🐶", "cavalo": "🐎", "passaro": "🐦", "cerveja": "🍺", "vinho": "🍷", "saudade": "🥀"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives portuguese words for grown-ups no emoji in safe mode", () => {
    for (const word of ["beijo", "morte", "diabo", "cerveja", "vinho"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("knows german", () => {
    for (const [word, emoji] of Object.entries({"liebe": "❤️", "herz": "❤️", "kuss": "💋", "tranen": "😭", "weinen": "😢", "lacheln": "😊", "glucklich": "😊", "traurig": "😔", "traum": "💭", "konigin": "👑", "konig": "👑", "madchen": "👧", "junge": "👦", "tod": "💀", "teufel": "😈", "feuer": "🔥", "mond": "🌙", "sonne": "☀️", "sterne": "⭐", "himmel": "🌌", "meer": "🌊", "regen": "🌧️", "nacht": "🌙", "blume": "🌸", "wolke": "☁️", "erde": "🌍", "berg": "⛰️", "geld": "💰", "tanzen": "💃", "tanz": "💃", "musik": "🎵", "auto": "🚗", "haus": "🏠", "hund": "🐶", "katze": "🐱", "pferd": "🐎", "vogel": "🐦", "bier": "🍺", "wein": "🍷"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives german words for grown-ups no emoji in safe mode", () => {
    for (const word of ["kuss", "tod", "teufel", "bier", "wein"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads German as it is written, with its capitals and umlauts", () => {
    expect(emojiFor("Herz")).toBe("❤️");
    expect(emojiFor("Tränen")).toBe("😭");
    expect(emojiFor("König")).toBe("👑");
    expect(emojiFor("Mädchen")).toBe("👧");
  });

  it("knows italian", () => {
    for (const [word, emoji] of Object.entries({"amore": "❤️", "cuore": "❤️", "bacio": "💋", "lacrime": "😭", "piangere": "😢", "felice": "😊", "sogno": "💭", "regina": "👑", "ragazza": "👧", "ragazzo": "👦", "diavolo": "😈", "fuoco": "🔥", "stella": "⭐", "stelle": "⭐", "notte": "🌙", "fiore": "🌸", "fiori": "🌸", "nuvola": "☁️", "montagna": "⛰️", "spiaggia": "🏖️", "pioggia": "🌧️", "soldi": "💰", "ballare": "💃", "ballo": "💃", "canzone": "🎵", "macchina": "🚗", "gatto": "🐱", "cavallo": "🐎", "uccello": "🐦", "birra": "🍺"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives italian words for grown-ups no emoji in safe mode", () => {
    for (const word of ["bacio", "diavolo", "birra"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("knows dutch", () => {
    for (const [word, emoji] of Object.entries({"liefde": "❤️", "hart": "❤️", "kus": "💋", "huilen": "😢", "lachen": "😂", "glimlach": "😊", "gelukkig": "😊", "verdrietig": "😔", "droom": "💭", "dromen": "💭", "koningin": "👑", "koning": "👑", "meisje": "👧", "jongen": "👦", "dood": "💀", "duivel": "😈", "vuur": "🔥", "maan": "🌙", "zon": "☀️", "ster": "⭐", "sterren": "⭐", "hemel": "☁️", "zee": "🌊", "bloem": "🌸", "bloemen": "🌸", "wolk": "☁️", "wolken": "☁️", "aarde": "🌍", "dansen": "💃", "muziek": "🎵", "huis": "🏠", "hond": "🐶", "kat": "🐱", "paard": "🐎", "wijn": "🍷", "regenboog": "🌈", "sneeuw": "❄️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives dutch for grown-ups no emoji in safe mode", () => {
    for (const word of ["kus", "dood", "duivel", "wijn"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("knows turkish", () => {
    for (const [word, emoji] of Object.entries({"kalp": "❤️", "opucuk": "💋", "gozyasi": "😭", "aglamak": "😢", "gulumseme": "😊", "mutlu": "😊", "uzgun": "😔", "ruya": "💭", "kralice": "👑", "kral": "👑", "kiz": "👧", "oglan": "👦", "olum": "💀", "seytan": "😈", "ates": "🔥", "gunes": "☀️", "yildiz": "⭐", "yildizlar": "⭐", "deniz": "🌊", "yagmur": "🌧️", "gece": "🌙", "cicek": "🌸", "cicekler": "🌸", "bulut": "☁️", "dunya": "🌍", "dag": "⛰️", "muzik": "🎵", "sarki": "🎵", "araba": "🚗", "kopek": "🐶", "kedi": "🐱", "bira": "🍺", "sarap": "🍷", "kelebek": "🦋", "ruzgar": "🌬️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives turkish for grown-ups no emoji in safe mode", () => {
    for (const word of ["opucuk", "olum", "seytan", "bira", "sarap"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads Turkish as it is written, with its dotless i and its marks", () => {
    expect(emojiFor("Yıldız")).toBe("⭐");
    expect(emojiFor("gözyaşı")).toBe(emojiFor("tears"));
    expect(emojiFor("Güneş")).toBe(emojiFor("sun"));
    expect(emojiFor("şarkı")).toBe(emojiFor("song"));
    // "Aşk" (love) would read as the English "ask": it has none.
    expect(emojiFor("ask")).toBeNull();
  });

  it("knows polish", () => {
    for (const [word, emoji] of Object.entries({"milosc": "❤️", "serce": "❤️", "pocalunek": "💋", "lzy": "😭", "plakac": "😢", "usmiech": "😊", "szczesliwy": "😊", "smutny": "😔", "marzenie": "💭", "krolowa": "👑", "krol": "👑", "dziewczyna": "👧", "chlopak": "👦", "smierc": "💀", "diabel": "😈", "ogien": "🔥", "ksiezyc": "🌙", "slonce": "☀️", "gwiazda": "⭐", "gwiazdy": "⭐", "niebo": "☁️", "morze": "🌊", "deszcz": "🌧️", "noc": "🌙", "kwiat": "🌸", "kwiaty": "🌸", "chmura": "☁️", "ziemia": "🌍", "gora": "⛰️", "pieniadze": "💰", "taniec": "💃", "tanczyc": "💃", "muzyka": "🎵", "piosenka": "🎵", "samochod": "🚗", "kot": "🐱", "kon": "🐎", "ptak": "🐦", "piwo": "🍺", "wino": "🍷", "motyl": "🦋"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives polish for grown-ups no emoji in safe mode", () => {
    for (const word of ["pocalunek", "smierc", "diabel", "piwo", "wino"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads Polish as it is written, with its ł and its marks", () => {
    expect(emojiFor("Miłość")).toBe("❤️");
    expect(emojiFor("łzy")).toBe(emojiFor("tears"));
    expect(emojiFor("księżyc")).toBe(emojiFor("moon"));
    expect(emojiFor("słońce")).toBe(emojiFor("sun"));
  });

  it("knows swedish", () => {
    for (const [word, emoji] of Object.entries({"karlek": "❤️", "hjarta": "❤️", "kyss": "💋", "tarar": "😭", "grata": "😢", "leende": "😊", "ledsen": "😔", "drom": "💭", "drottning": "👑", "flicka": "👧", "pojke": "👦", "doden": "💀", "djavul": "😈", "eld": "🔥", "stjarna": "⭐", "stjarnor": "⭐", "hav": "🌊", "regn": "🌧️", "natt": "🌙", "blomma": "🌸", "blommor": "🌸", "moln": "☁️", "jorden": "🌍", "pengar": "💰", "dansa": "💃", "bil": "🚗", "hus": "🏠", "katt": "🐱", "fagel": "🐦", "fjaril": "🦋", "sno": "❄️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives swedish for grown-ups no emoji in safe mode", () => {
    for (const word of ["kyss", "doden", "djavul"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads Swedish with its å, ä and ö, and leaves its English look-alikes alone", () => {
    expect(emojiFor("Kärlek")).toBe("❤️");
    expect(emojiFor("stjärnor")).toBe(emojiFor("stars"));
    expect(emojiFor("fjäril")).toBe(emojiFor("butterfly"));
    // "hast" (horse), "öl" (beer) and "kung" (king) would read as "thou hast",
    // "good ol' boys" and kung fu: they have none.
    expect(emojiFor("hast")).toBeNull();
    expect(emojiFor("ol")).toBeNull();
    expect(emojiFor("kung")).toBeNull();
  });

  it("knows norwegian and danish", () => {
    for (const [word, emoji] of Object.entries({"kjaerlighet": "❤️", "kaerlighed": "❤️", "hjerte": "❤️", "kys": "💋", "tarer": "😭", "graede": "😢", "smil": "😊", "lykkelig": "😊", "trist": "😔", "drommer": "💭", "dronning": "👑", "konge": "👑", "jente": "👧", "pige": "👧", "gutt": "👦", "dreng": "👦", "dod": "💀", "djevel": "😈", "djaevel": "😈", "ild": "🔥", "stjerne": "⭐", "stjerner": "⭐", "regnbue": "🌈", "blomst": "🌸", "blomster": "🌸", "jord": "🌍", "fjell": "⛰️", "bjerg": "⛰️", "penger": "💰", "penge": "💰", "hest": "🐎", "fugl": "🐦", "sommerfugl": "🦋", "sne": "❄️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives norwegian and danish for grown-ups no emoji in safe mode", () => {
    for (const word of ["kys", "dod", "djevel", "djaevel"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads Norwegian and Danish with their æ, ø and å", () => {
    expect(emojiFor("Kjærlighet")).toBe("❤️");
    expect(emojiFor("kærlighed")).toBe("❤️");
    expect(emojiFor("drømmer")).toBe(emojiFor("dream"));
    expect(emojiFor("tårer")).toBe(emojiFor("tears"));
    // "grate" (cry) is an English word: it has none.
    expect(emojiFor("grate")).toBeNull();
  });

  it("knows tagalog", () => {
    for (const [word, emoji] of Object.entries({"mahal": "❤️", "pagmamahal": "❤️", "puso": "❤️", "halik": "💋", "luha": "😭", "iyak": "😢", "ngiti": "😊", "masaya": "😊", "malungkot": "😔", "panaginip": "💭", "reyna": "👑", "hari": "👑", "dalaga": "👧", "binata": "👦", "kamatayan": "💀", "demonyo": "😈", "apoy": "🔥", "buwan": "🌙", "araw": "☀️", "bituin": "⭐", "langit": "☁️", "dagat": "🌊", "ulan": "🌧️", "gabi": "🌙", "bulaklak": "🌸", "ulap": "☁️", "bundok": "⛰️", "sayaw": "💃", "musika": "🎵", "kanta": "🎵", "kotse": "🚗", "bahay": "🏠", "aso": "🐶", "pusa": "🐱", "kabayo": "🐎", "ibon": "🐦", "serbesa": "🍺", "alak": "🍷", "paruparo": "🦋"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives tagalog for grown-ups no emoji in safe mode", () => {
    for (const word of ["halik", "kamatayan", "demonyo", "serbesa", "alak"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("knows indonesian and malay", () => {
    for (const [word, emoji] of Object.entries({"cinta": "❤️", "hati": "❤️", "cium": "💋", "ciuman": "💋", "menangis": "😢", "tangis": "😢", "senyum": "😊", "bahagia": "😊", "sedih": "😔", "mimpi": "💭", "ratu": "👑", "raja": "👑", "gadis": "👧", "kematian": "💀", "setan": "😈", "api": "🔥", "bulan": "🌙", "matahari": "☀️", "bintang": "⭐", "laut": "🌊", "hujan": "🌧️", "malam": "🌙", "bunga": "🌸", "awan": "☁️", "dunia": "🌍", "gunung": "⛰️", "uang": "💰", "menari": "💃", "tarian": "💃", "lagu": "🎵", "mobil": "🚗", "rumah": "🏠", "anjing": "🐶", "kucing": "🐱", "kuda": "🐎", "burung": "🐦", "bir": "🍺", "kupu": "🦋", "pelangi": "🌈", "salju": "❄️"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives indonesian and malay for grown-ups no emoji in safe mode", () => {
    for (const word of ["cium", "ciuman", "kematian", "setan", "bir"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("knows romanian", () => {
    for (const [word, emoji] of Object.entries({"dragoste": "❤️", "iubire": "❤️", "iubesc": "❤️", "inima": "❤️", "inimi": "❤️", "sarut": "💋", "saruturi": "💋", "lacrimi": "😭", "plang": "😢", "zambet": "😊", "fericit": "😊", "fericita": "😊", "trista": "😔", "visez": "💭", "rege": "👑", "fata": "👧", "baiat": "👦", "moarte": "💀", "diavol": "😈", "foc": "🔥", "soare": "☀️", "stea": "⭐", "cer": "🌌", "ploaie": "🌧️", "noapte": "🌙", "floare": "🌸", "flori": "🌸", "pamant": "🌍", "munte": "⛰️", "bani": "💰", "dansez": "💃", "dansam": "💃", "muzica": "🎵", "cantec": "🎵", "inger": "😇", "bere": "🍺", "telefon": "📱", "masina": "🚗", "copil": "👶", "pisica": "🐱", "catel": "🐶", "cafea": "☕", "lume": "🌍", "ochi": "👀", "trandafir": "🌹", "zapada": "❄️", "iarna": "❄️", "vara": "🌞", "petrecere": "🎉", "sampanie": "🍾"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives romanian for grown-ups no emoji in safe mode", () => {
    for (const word of ["sarut", "saruturi", "moarte", "diavol", "bere", "sampanie"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });
  it("reads romanian with its letters, written either way", () => {
    expect(emojiFor("inimă")).toBe("❤️");
    expect(emojiFor("pământ")).toBe("🌍");
    expect(emojiFor("zăpadă")).toBe("❄️");
    // "ț" with a comma below, and "ţ" with a cedilla as older keyboards type it.
    expect(emojiFor("cățel")).toBe("🐶");
    expect(emojiFor("căţel")).toBe("🐶");
  });
  it("reads german written with ß as with ss", () => {
    // Older lyrics keep the spelling from before 1996: "Kuß" is "Kuss".
    expect(emojiFor("Kuß")).toBe("💋");
    expect(emojiFor("KUẞ")).toBe("💋");
    expect(emojiFor("Kuss")).toBe("💋");
  });

  it("knows czech and slovak", () => {
    for (const [word, emoji] of Object.entries({"laska": "❤️", "srdce": "❤️", "polibek": "💋", "bozk": "💋", "slzy": "😭", "usmev": "😊", "stastny": "😊", "kralovna": "👑", "holka": "👧", "dievca": "👧", "kluk": "👦", "chlapec": "👦", "smrt": "💀", "dabel": "😈", "diabol": "😈", "ohen": "🔥", "slunce": "☀️", "slnko": "☀️", "hvezda": "⭐", "hvezdy": "⭐", "hviezda": "⭐", "hviezdy": "⭐", "nebe": "🌌", "dest": "🌧️", "dazd": "🌧️", "mesic": "🌙", "mesiac": "🌙", "kvetina": "🌸", "kvety": "🌸", "kvet": "🌸", "svet": "🌍", "penize": "💰", "peniaze": "💰", "tanec": "💃", "tancit": "💃", "tancovat": "💃", "hudba": "🎵", "pisen": "🎵", "piesen": "🎵", "andel": "😇", "anjel": "😇", "pivo": "🍺", "dite": "👶", "kocka": "🐱", "macka": "🐱", "kava": "☕", "oci": "👀", "ruze": "🌹", "ruza": "🌹", "snih": "❄️", "sneh": "❄️", "zima": "❄️", "leto": "🌞", "oslava": "🎉"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives czech and slovak for grown-ups no emoji in safe mode", () => {
    for (const word of ["polibek", "bozk", "smrt", "dabel", "diabol", "pivo"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads czech and slovak with their accents", () => {
    expect(emojiFor("láska")).toBe("❤️");
    expect(emojiFor("Hvězdy")).toBe("⭐");
    expect(emojiFor("déšť")).toBe("🌧️");
    expect(emojiFor("růže")).toBe("🌹");
    expect(emojiFor("ďábel", true)).toBeNull();
  });

  it("knows hungarian", () => {
    for (const [word, emoji] of Object.entries({"szerelem": "❤️", "szerelmem": "❤️", "sziv": "❤️", "csok": "💋", "konnyek": "😭", "sirok": "😢", "mosoly": "😊", "boldog": "😊", "szomoru": "😔", "alom": "💭", "kiraly": "👑", "kiralyno": "👑", "lany": "👧", "fiu": "👦", "ordog": "😈", "tuz": "🔥", "csillag": "⭐", "csillagok": "⭐", "ejszaka": "🌙", "virag": "🌸", "viragok": "🌸", "vilag": "🌍", "hegy": "⛰️", "penz": "💰", "tanc": "💃", "tancolj": "💃", "zene": "🎵", "angyal": "😇", "bor": "🍷", "macska": "🐱", "kutya": "🐶", "kave": "☕", "szem": "👀", "rozsa": "🌹", "tenger": "🌊", "nyar": "🌞", "buli": "🎉"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives hungarian for grown-ups no emoji in safe mode", () => {
    for (const word of ["csok", "ordog", "bor"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads hungarian with its long accents", () => {
    expect(emojiFor("szív")).toBe("❤️");
    expect(emojiFor("Tűz")).toBe("🔥");
    expect(emojiFor("könnyek")).toBe("😭");
    expect(emojiFor("rózsa")).toBe("🌹");
    // "Halál" (death) would be read as "halal": it has none.
    expect(emojiFor("halál")).toBeNull();
  });

  it("knows finnish", () => {
    for (const [word, emoji] of Object.entries({"rakkaus": "❤️", "sydan": "❤️", "suudelma": "💋", "kyyneleet": "😭", "itken": "😢", "hymy": "😊", "onnellinen": "😊", "surullinen": "😔", "unelma": "💭", "kuningas": "👑", "kuningatar": "👑", "tytto": "👧", "poika": "👦", "kuolema": "💀", "paholainen": "😈", "aurinko": "☀️", "tahdet": "⭐", "taivas": "🌌", "kuu": "🌙", "kukka": "🌸", "kukat": "🌸", "maailma": "🌍", "vuori": "⛰️", "tanssi": "💃", "tanssii": "💃", "musiikki": "🎵", "laulu": "🎵", "enkeli": "😇", "olut": "🍺", "viini": "🍷", "kissa": "🐱", "koira": "🐶", "kahvi": "☕", "silmat": "👀", "ruusu": "🌹", "lumi": "❄️", "talvi": "❄️", "juhla": "🎉"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives finnish for grown-ups no emoji in safe mode", () => {
    for (const word of ["suudelma", "kuolema", "paholainen", "olut", "viini"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads finnish with its accents", () => {
    expect(emojiFor("Sydän")).toBe("❤️");
    expect(emojiFor("tähdet")).toBe("⭐");
    expect(emojiFor("tyttö")).toBe("👧");
    // "Meri" (sea) and "raha" (money) are Hindi words too: they have none.
    expect(emojiFor("meri")).toBeNull();
    expect(emojiFor("raha")).toBeNull();
  });

  it("knows greek", () => {
    for (const [word, emoji] of Object.entries({"αγαπη": "❤️", "καρδια": "❤️", "φιλι": "💋", "δακρυα": "😭", "κλαιω": "😢", "χαμογελο": "😊", "χαρα": "😊", "λυπη": "😔", "ονειρο": "💭", "ονειρα": "💭", "βασιλιας": "👑", "βασιλισσα": "👑", "κοριτσι": "👧", "αγορι": "👦", "θανατος": "💀", "διαβολος": "😈", "φωτια": "🔥", "ηλιος": "☀️", "αστερι": "⭐", "αστερια": "⭐", "ουρανος": "🌌", "βροχη": "🌧️", "νυχτα": "🌙", "φεγγαρι": "🌙", "λουλουδι": "🌸", "λουλουδια": "🌸", "κοσμος": "🌍", "βουνο": "⛰️", "λεφτα": "💰", "χορος": "💃", "χορευω": "💃", "μουσικη": "🎵", "τραγουδι": "🎵", "αγγελος": "😇", "μπυρα": "🍺", "κρασι": "🍷", "θαλασσα": "🌊", "γατα": "🐱", "σκυλος": "🐶", "καφες": "☕", "ματια": "👀", "τριανταφυλλο": "🌹", "χιονι": "❄️", "καλοκαιρι": "🌞", "γιορτη": "🎉"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives greek for grown-ups no emoji in safe mode", () => {
    for (const word of ["φιλι", "θανατος", "διαβολος", "μπυρα", "κρασι"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads greek with or without its accents, in capitals too", () => {
    expect(emojiFor("αγάπη")).toBe("❤️");
    expect(emojiFor("ΑΓΑΠΗ")).toBe("❤️");
    expect(emojiFor("Κόσμος!")).toBe("🌍");
    expect(emojiFor("ΟΥΡΑΝΟΣ")).toBe("🌌");
    expect(emojiFor("θάλασσα")).toBe("🌊");
    expect(emojiFor("φιλί", true)).toBeNull();
  });

  it("knows russian", () => {
    for (const [word, emoji] of Object.entries({"любовь": "❤️", "сердце": "❤️", "поцелуи": "💋", "слезы": "😭", "плачу": "😢", "улыбка": "😊", "счастье": "😊", "грусть": "😔", "мечта": "💭", "король": "👑", "королева": "👑", "девочка": "👧", "мальчик": "👦", "смерть": "💀", "дьявол": "😈", "огонь": "🔥", "солнце": "☀️", "звезда": "⭐", "звезды": "⭐", "небо": "🌌", "дождь": "🌧️", "ночь": "🌙", "луна": "🌙", "цветы": "🌸", "мир": "🌍", "горы": "⛰️", "деньги": "💰", "танец": "💃", "танцуи": "💃", "музыка": "🎵", "песня": "🎵", "ангел": "😇", "пиво": "🍺", "вино": "🍷", "водка": "🍸", "море": "🌊", "телефон": "📱", "машина": "🚗", "ребенок": "👶", "кошка": "🐱", "собака": "🐶", "кофе": "☕", "глаза": "👀", "роза": "🌹", "снег": "❄️", "зима": "❄️", "лето": "🌞", "праздник": "🎉"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives russian for grown-ups no emoji in safe mode", () => {
    for (const word of ["поцелуи", "смерть", "дьявол", "пиво", "вино", "водка"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads russian with ё and й as lyrics write them", () => {
    expect(emojiFor("Любовь")).toBe("❤️");
    expect(emojiFor("звёзды")).toBe("⭐");
    expect(emojiFor("слёзы")).toBe("😭");
    expect(emojiFor("танцуй!")).toBe("💃");
    expect(emojiFor("поцелуй", true)).toBeNull();
  });

  it("knows ukrainian", () => {
    for (const [word, emoji] of Object.entries({"кохання": "❤️", "серце": "❤️", "поцілунок": "💋", "сльози": "😭", "усмішка": "😊", "щастя": "😊", "мрія": "💭", "дівчина": "👧", "хлопець": "👦", "диявол": "😈", "вогонь": "🔥", "сонце": "☀️", "зірка": "⭐", "зірки": "⭐", "дощ": "🌧️", "ніч": "🌙", "місяць": "🌙", "квіти": "🌸", "світ": "🌍", "гроші": "💰", "танцюи": "💃", "музика": "🎵", "пісня": "🎵", "янгол": "😇", "кава": "☕", "очі": "👀", "сніг": "❄️", "літо": "🌞", "свято": "🎉", "кіт": "🐱"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives ukrainian for grown-ups no emoji in safe mode", () => {
    for (const word of ["поцілунок", "диявол"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads ukrainian, and what it shares with russian", () => {
    expect(emojiFor("Кохання")).toBe("❤️");
    expect(emojiFor("танцюй")).toBe("💃");
    expect(emojiFor("зірки")).toBe("⭐");
    // The same word in both languages.
    expect(emojiFor("небо")).toBe("🌌");
    expect(emojiFor("поцілунок", true)).toBeNull();
  });

  it("knows croatian, serbian and bosnian", () => {
    for (const [word, emoji] of Object.entries({"ljubav": "❤️", "ljubavi": "❤️", "srce": "❤️", "srca": "❤️", "poljubac": "💋", "suze": "😭", "osmijeh": "😊", "sretan": "😊", "tuzan": "😔", "kralj": "👑", "kraljica": "👑", "djevojka": "👧", "djecak": "👦", "vrag": "😈", "vatra": "🔥", "sunce": "☀️", "zvijezda": "⭐", "zvijezde": "⭐", "kisa": "🌧️", "mjesec": "🌙", "cvijece": "🌸", "svijet": "🌍", "planina": "⛰️", "novac": "💰", "ples": "💃", "plesati": "💃", "glazba": "🎵", "muzika": "🎵", "pjesma": "🎵", "andjeo": "😇", "snijeg": "❄️", "ljeto": "🌞", "zabava": "🎉"})) {
      expect(emojiFor(word)).toBe(emoji);
    }
  });

  it("gives croatian, serbian and bosnian for grown-ups no emoji in safe mode", () => {
    for (const word of ["poljubac", "vrag"]) {
      expect(emojiFor(word)).not.toBeNull();
      expect(emojiFor(word, true)).toBeNull();
    }
  });

  it("reads croatian, serbian and bosnian, with đ as dj", () => {
    expect(emojiFor("Ljubav")).toBe("❤️");
    expect(emojiFor("kiša")).toBe("🌧️");
    expect(emojiFor("dječak")).toBe("👦");
    expect(emojiFor("anđeo")).toBe("😇");
    expect(emojiFor("ANĐEO")).toBe("😇");
    expect(emojiFor("andjeo")).toBe("😇");
  });
});

describe("a line's words with their emojis", () => {
  it("gives each word its emoji, and keeps the spaces as they were", () => {
    expect(withEmojis("Set the  world on fire!", false)).toEqual([
      { text: "Set", emoji: null },
      { text: " ", emoji: null },
      { text: "the", emoji: null },
      { text: "  ", emoji: null },
      { text: "world", emoji: "🌍" },
      { text: " ", emoji: null },
      { text: "on", emoji: null },
      { text: " ", emoji: null },
      { text: "fire!", emoji: "🔥" },
    ]);
  });

  it("puts the words back together as the line was", () => {
    const line = "  Kiss me, (kiss me) under the rain ";
    expect(withEmojis(line, false).map((piece) => piece.text).join("")).toBe(line);
  });

  it("leaves grown-up words without one in safe mode", () => {
    expect(withEmojis("kiss the fire", true).map((piece) => piece.emoji)).toEqual([null, null, null, null, "🔥"]);
  });

  it("has nothing for an empty line", () => {
    expect(withEmojis("", false)).toEqual([]);
  });
});
