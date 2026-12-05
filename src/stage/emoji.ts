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
  america: "🇺🇸", war: "⚔️", fight: "🥊", fighting: "🥊", win: "🏆", winning: "🏆", winner: "🏆",
  champion: "🏆", hundred: "💯",   light: "💡", lights: "💡", dark: "🌑", darkness: "🌑", magic: "✨", shine: "✨", shining: "✨",
  sparkle: "✨",   forever: "♾️", infinity: "♾️", lucky: "🍀", luck: "🍀", poison: "☠️", drugs: "💊", pill: "💊",
  pills: "💊", sex: "🔞", sexy: "🔥", boss: "😎", vibe: "✨", vibes: "✨", mood: "🎭",
  goodbye: "👋", hello: "👋", bye: "👋", };

/** The emoji for `word`, or null when it has none. Case, the marks around a
 * word ("fire!", "(love)") and a plain plural or "-in'" ending do not matter. */
export function emojiFor(word: string): string | null {
  const plain = word
    .toLowerCase()
    .replace(/[’']/g, "'")
    .replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}']+$/gu, "")
    .replace(/'s$/, "")
    .replace(/in'$/, "ing");
  if (!plain) return null;
  const own = (key: string) => (Object.prototype.hasOwnProperty.call(EMOJI, key) ? EMOJI[key] : null);
  return own(plain) ?? (plain.length > 3 && plain.endsWith("s") ? own(plain.slice(0, -1)) : null);
}
