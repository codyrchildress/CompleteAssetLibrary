//! Non-destructive classification for store products. Rules run on imported fields only.
use regex::{Regex, RegexSet};
use serde_json::{json, Value};
use std::sync::LazyLock;

type Rules = &'static [(&'static str, &'static str)];

// Order matters. A "forest ambience" is audio, and a "terrain editor" is a tool.
const TYPES: Rules = &[
    // Specific formats and functions outrank the theme or subject in the title.
    (
        "Template",
        r"complete kit|fundamentals|(?:fps|puzzle|endless runner) (?:puzzle )?kit|mutable sample",
    ),
    (
        "Tool",
        r"(?:audio|sound|niagara|vfx|animation|shader) (?:visualizers?|tools?|editors?|plug ?ins?|managers?)|flock system",
    ),
    (
        "VFX",
        concat!(
            r"niagara (?:vfx|fx|effects?|particles?|system|pack|examples|stylized|explosions?|fire|footstep)|vdb|",
            r"muzzle flash|impact frames|vhs (?:effects?|filters?)|speed effects",
        ),
    ),
    (
        "3D Model",
        concat!(
            r"(?:low poly|construction|farm|machine|garden|hand|industrial) tools|(?:tools|weapons) (?:and |",
            r"machine )*props|(?:battle )?tank blueprints?|(?:cargo|industrial) ships?",
        ),
    ),
    (
        "Tool",
        concat!(
            r"(?:interaction|movement|combat|cannon|cover|damage|audio|travel|simulation|placement|spell|attack|",
            r"spawn|traffic|attribute|grab|leveling|phone|file|footstep|swimming|rpg|ability|dialog|quest|",
            r"targeting|input|crafting|skill|save|building|weapon|equipment|crowd|farming|blueprint|vending|",
            r"pawnshop|grass|destruction|destructible glass) systems?|",
            r"(?:actor|bodycam|camera|gameplay|movement|deform|dodge|dodge it|interaction|replicated|inventory) components?|",
            r"blueprint (?:assist|nodes?|libraries|library|functions?|utilities|pack)|(?:in|for) blueprints|",
            r"(?:ai|enemy|object|universal) spawners?|(?:enemy|npc|crowd|traffic|seek) ai|(?:photo|camera) mode|",
            r"live link|livelink|input mapping|camera rig|cine cam|universal camera|gameplay tags?|",
            r"(?:project|mesh|asset|path) (?:cleaner|creator|painter|builder)|image (?:and gif )?loader|",
            r"cloth simulation|node canvas|text mesh pro|path grid|procedural generation|lighting kit|",
            r"toolsets?|(?:standard|file) library|level design assistant|(?:actor|layer) locker|outliner|endless runner creator",
        ),
    ),
    (
        "Template",
        concat!(
            r"starter game|sample (?:game|content|project)|game demo|(?:broadcast|motion design|crowd|",
            r"point cloud|deformer) sample|(?:fps|shooter|survival) starter kit|level design principles",
        ),
    ),
    (
        "UI",
        r"mini ?maps?|input prompts?|loading screens?|hmi design|interface kit|floating text",
    ),
    (
        "VFX",
        r"niagara|(?:screen|camera|slash|impact|weather|speed|vhs|post process) effects?|volumetrics|(?:magic|spell) abilities",
    ),
    (
        "Animation",
        r"anim sets?|sample motions?|motion library|actor core|blend poses?|motion matching|emotes?|anim sequences?",
    ),
    (
        "Audio",
        r"sound design|sound library|voice overs?|orchestral tracks?|ambient loops?|music loops?",
    ),
    (
        "Audio",
        concat!(
            r"sfx|sound ?fx|sound effects?|sounds|music|soundtracks?|footsteps|soundscapes?|",
            r"audio clips?|ambience|foley|voice pack|sound pack|audio pack|audio bundle|audio library",
        ),
    ),
    (
        "Template",
        concat!(
            r"templates?|complete (mobile |casual |puzzle |unity )?games?|sample projects?|",
            r"game (kits?|starter|templates?|examples?)|gameplay samples?|demo projects?|",
            r"example scenes?|sample scenes?|examples|samples|game with ai|",
            r"complete [a-z]+ game|hyper casual|platformer pack|",
            r"simulator|example projects?|tech demo|tutorials?|game ready project|",
            r"starter projects?|game bundle|games bundle|full game|game source code|",
            r"game project|game samples?|platformer kit|rpg (farming )?kit|adventure kit|",
            r"quiz kit|multiplayer fps|mmorpg engine",
        ),
    ),
    (
        "3D Model",
        r"(?:mining|blacksmith) (?:props|tools)|mining pack|space fighters?",
    ),
    ("Environment", r"modular city (?:with|pack)"),
    (
        "Tool",
        concat!(
            r"editors?|toolkits?|tools?|plug ?ins?|extensions?|utilities|utility|generators?|",
            r"controllers?|character movement|locomotion system|visual scripting|scripting|",
            r"localization|pathfinding|path finding|inspector|serialization|serializer|",
            r"exporter|importer|mesh creator|mesh to terrain|hero maker|art maker|",
            r"character (creator|maker|builder)|camera (system|controller)|physics|profiler|",
            r"optimizer|integration|sdk|frameworks?|engines?|dialogue system|input system|",
            r"save system|inventory system|behaviou?r trees?|ai system|enemy ai|builder|",
            r"patcher|manager|animator|fps counter|speech recognition|map graph|unit maker|",
            r"culling|scenes? switcher|game launcher|scene loader|level designer|",
            r"terrain composer|split screen|animation system|pooling|lod system|",
            r"controller add on|networking|[a-z]+(?:editor|toolkit)|control time|",
            r"camera shake|word filter|anti cheat|lighting solution|light probes|",
            r"lighting (?:2d|hdrp)|inventory|transform handles|predictor|algorithms?|",
            r"detector|navigation system|touch gestures|procedural [a-z]+ generation|",
            r"swinging system|gradient maker|game creator|mcp for unity|recorder|smooth sync|",
            r"cloth simulation|real ?time painting|starter assets first ?person|",
            r"voice recognition|lights and shadows|combat system|game managers",
        ),
    ),
    ("Audio", r"audio"),
    ("Shader", r"shaders?|shadergraph|shader graph"),
    (
        "VFX",
        concat!(
            r"vfx|visual effects?|particles?|particle systems?|fx|projectiles?|lens flares?|",
            r"volumetric (blood|clouds|fog|lights?)|screen damage|confetti|spell effects?|",
            r"fullscreen effects?|lightning effects?|laser beams?|magic effects?|",
            r"impact effects?|explosion effects?|attack indicators|explosions?|motion blur|",
            r"edge detection|outlines and highlights|blood effects|shields and barriers|",
            r"thrusters|post processing|trip effect|auto exposure|lasers?|fire pack|",
            r"water system|real time weather|mirrors and reflections",
        ),
    ),
    (
        "Animation",
        r"animations?|mocap|mo cap|motion capture|motion pack|basic motions|animset|movement pack|anim pack",
    ),
    (
        "UI",
        concat!(
            r"motion titles|ui|gui|ugui|icons?|interface|cursors?|crosshairs?|hud|menus?|",
            r"tooltip|health bars?|healthbar|progress bars?|damage numbers|buttons|user interface",
        ),
    ),
    ("Font", r"fonts?|typefaces?"),
    (
        "Material",
        r"materials?|textures?|decals?|substance|surfaces?|matcaps?",
    ),
    (
        "Image",
        r"tilesets?|sprite ?sheets?|tile ?maps?|bitmap brush(?:es)?",
    ),
    (
        "3D Model",
        r"pumpkins?|props collection|(?:furniture|store|workshop) props|wood(?:en)? box(?:es)?|pendant|ships? package",
    ),
    (
        "Environment",
        concat!(
            r"vegetation|foliage|(?:beech|maple) forest|(?:cowboy|western) town|(?:destruction|",
            r"construction) site|broadcast studio|(?:futuristic|ancient) structures|shooting range|military trench",
        ),
    ),
    // Clothing and hair are assets in their own right, even for a named character system.
    (
        "3D Model",
        concat!(
            r"grooms?|ponytails?|braids?|dreads|hair (?:pack|cards?|styles?)|haircuts?|wardrobe|clothing pack|",
            r"apparel|jackets?|hats?|shirts?|pants|shorts|skirts?|jeans?|boots?|loafers?|oxfords|sneakers?|hightops|flip flops?|",
            r"hoodies?|sweatshirts?|sweaters?|uniforms?|dresses|formal dress|dress womens|body suit|cloaks?|gloves?|robes?|",
            r"blouses?|streetwear|belts?|armou?rs?|accessories|costumes?|masks?|(?:base|body) mesh",
        ),
    ),
    (
        "Character",
        concat!(
            r"golems?|berserkers?|assassins?|ninjas?|bandits?|gangsters?|paladins?|samurai|troopers?|soldiers?|",
            r"mercenar(?:y|ies)|commandos?|cowboys?|mannequins?|policem[ae]n|kitsune|lizardman|beasts?\d*|kraken|",
            r"fawns?|bulls?|rats?|raccoons?|sheep|deer|zebras?|meerkats?|german shepherds?|parasites?|symbiotes?|",
            r"reptiles?|metahumans?|meta humans?|girls?|boys?|survival man|crowd\d+",
        ),
    ),
    (
        "3D Model",
        concat!(
            r"machine guns?|rifles?|submachine guns?|firearms?|armou?ry|drones?|turrets?|tanks?|submarines?|",
            r"motorcycles?|motorbikes?|suvs?|sailboats?|battleships?|ufos?|aircraft|helicopters?|fighter jets?|",
            r"axes|golden axe|swords? pack|round shields?|katanas?|blockades?|",
            r"crates?|rubble|debris|clay pots?|pottery|dinnerware|kitchenware|pipes?|vents?|",
            r"armchairs?|sofas?|typewriters?|fences?|tents?|supply crates?|treasures?|loot set|collectables?|",
            r"corals?|bananas?|(?:road|street|apocalyptic) signs?|(?:modular|old) wall|",
            r"maples?|hornbeams?|beeches|beech|alders?|hazel|chestnuts?|willows?|bush(?:es)?",
        ),
    ),
    (
        "Environment",
        concat!(
            r"basements?|tunnels?|alley(?:s|ways)?|slums?|gym(?:nasium)?|schools?|classrooms?|hallways?|",
            r"(?:clock|watch|medieval|wizard|radio|water) towers?|palaces?|cathedrals?|halls?|chapels?|",
            r"courtyards?|churches|barns?|crypts?|fortresses?|",
            r"(?:gas|service|sci ?fi|water|train|metro|subway|star) stations?|stadiums?|railways?|subways?|docks?|",
            r"facilit(?:y|ies)|workshops?|studios? interior|labs?|museums?|galleries|shops?|stores?|bazaar|",
            r"scrapyards?|bridges?|industrial (?:area|infrastructure|zone|complex)|construction sites?|",
            r"industrial park|(?:theme|style|city|amusement) park|concert stage|(?:sci ?fi|cyberpunk) bar|",
            r"rooms?|kitchens?|bakery|shelters?|valleys?|coasts?|beaches|beach|coves?|reefs?|",
            r"volcano(?:es)?|lava fields?|quarr(?:y|ies)|wastelands?|grasslands?|underwater world|",
            r"(?:procedural|random|viking|cube) worlds?|(?:dynamic|low poly|stylized) nature|",
            r"architecture|sci ?fi structures?|sky|skydomes?|(?:dreams|world|desert|forest) env",
        ),
    ),
    (
        "Material",
        concat!(
            r"(?:brick|tile|wood|stone) floor|(?:realistic|frosted|stained) glass|light profiles?|(?:seamless|",
            r"tileable|pbr) (?:brick|stone|asphalt|wood|grass)",
        ),
    ),
    ("Character", r"street fighters?"),
    (
        "Environment",
        concat!(
            r"sky ?box(?:es)?|skies|landscapes?|environments?|villages?|towns?|dungeons?|",
            r"buildings?|neighbou?rhoods?|interiors?|exteriors?|archviz|forests?|woodlands?|",
            r"jungle|gardens?|terrains?|mountains?|islands?|city|cities|streets?|apartments?|",
            r"ruins|castles?|temples?|sewers?|nature pack|foliage|meadows?|houses?|cabins?|",
            r"mansions?|taverns?|factory|warehouses?|restaurants?|space colony|space station|",
            r"living space|ramen shop|art gallery|roads|medieval world|countryside|graveyard|",
            r"church|marketplace|farm pack|viking village|desert|cemetery|caves?|biomes?|",
            r"harbou?r|outpost|cityscape|laborator(?:y|ies)|corridors?|office|hospitals?|",
            r"prisons?|airports?|suburbs?|(?:sci fi|scifi|space) base|isles|nightclubs?|",
            r"tv studio|(?:fantasy|medieval) locations",
        ),
    ),
    (
        "Character",
        concat!(
            r"characters?|humanoids?|heroes|hero|villains?|knights?|warriors?|fighters?|",
            r"survivors?|lad(?:y|ies)|women|woman|female|male|humans?|npcs?|",
            r"avatars?|monsters?|zombies?|enemies|enemy|animals?|creatures?|goblins?|",
            r"dragons?|wyverns?|wyrms?|dinosaurs?|horses?|fish|sharks?|crabs?|shrimp|",
            r"turtles?|octopus|whales?|dolphins?|underwater crea\w*|ocean predator|sea life|",
            r"aqua life|birds?|dogs?|cats?|foxes|fox|spiders?|insects?|butterfl(?:y|ies)|",
            r"bears?|wolves|wolf|snakes?|bats?|lions?|cows?|frogs?|rabbits?|undead|",
            r"skeletons?|orcs?|elves|elf|demons?|wizards?|mages?|robots?|cute series|",
            r"fantasy pets?|boss pack|maids?|dwarves|people|slimes?|kaiju|titans?|",
            r"goalkeepers?|succubus|mollusks?|mechs?",
        ),
    ),
    (
        "3D Model",
        concat!(
            r"3d models?|3d art|low poly model|props?|furniture|candles?|vehicles?|cars?|",
            r"karts?|spaceships?|trucks?|trees?|rocks?|gems?|gemstones?|equipments?|",
            r"modular objects|collectibles?|crystals?|food pack|bread|fruit market|altars?|",
            r"barrels?|containers?|coins?|treasure chest|dungeon items|resources? bundle|",
            r"plants?|flowers?|mushrooms?|shrooms|bicycles?|trains?|boats?|space ships?|",
            r"poly art|polyart|toon pack|model pack|3d assets|industrial pack|outfits?|",
            r"chairs?|fruits|vegetables|weapons?|arsenal|blasters?|pistols?|battleships?|polygon [a-z ]+ pack",
        ),
    ),
    (
        "Image",
        concat!(
            r"hex tiles|2d pack|sprites?|pixel art|pixel pack|",
            r"2d art|2d backgrounds?|illustrations?|portraits?|2d tiles|hand drawn",
        ),
    ),
];

const LABEL_TYPES: &[(&str, &str)] = &[
    ("characters", "Character"),
    ("animation", "Animation"),
    ("audio", "Audio"),
    ("music", "Audio"),
    ("fx", "VFX"),
    ("vfx", "VFX"),
    ("materials", "Material"),
    ("textures", "Material"),
    ("environments", "Environment"),
    ("editortools", "Tool"),
    ("3d models", "3D Model"),
    ("templates", "Template"),
    ("scripting", "Tool"),
    ("charactercontrollers", "Tool"),
    ("camera", "Tool"),
    ("physics", "Tool"),
    ("leveldesign", "Tool"),
    ("ai", "Tool"),
    ("shaders", "Shader"),
    ("ui", "UI"),
    ("sky", "Environment"),
];

pub(crate) fn label_type(labels: &[String]) -> Option<(&'static str, &str)> {
    LABEL_TYPES.iter().find_map(|&(tag, kind)| {
        labels
            .iter()
            .find(|s| s.eq_ignore_ascii_case(tag))
            .map(|s| (kind, s.as_str()))
    })
}

const TAGS: Rules = &[
    (
        "Fantasy",
        concat!(
            r"fantasy|medieval|mages?|wizards?|dragons?|wyverns?|orcs?|goblins?|dungeons?|",
            r"elves|elven|dwarves|sorcery|spellbook|spellcasting|magic|magical|enchanted|knights?|golems?|",
            r"paladins?|mythical|berserkers?|necromancers?",
        ),
    ),
    (
        "Medieval",
        r"medieval|knights?|castles?|vikings?|stronghold|fortresses?|feudal|chainmail",
    ),
    (
        "Magic",
        r"magical|magic|wizards?|spells?|spellbook|spellcasting|sorcery|mages?|arcane",
    ),
    (
        "Sci-Fi",
        concat!(
            r"sci ?fi|science fiction|futuristic|cyber ?punk|spaceships?|ufos?|",
            r"space (ships?|station|colony|shooter)|robots?|aliens?|mechs?|starships?|cyborgs?",
        ),
    ),
    (
        "Space",
        r"spaceships?|space|stars?|galaxy|planets?|starships?|jupiter|neptune|saturn|uranus|moon|lunar|black hole|cosmic",
    ),
    ("Cyberpunk", r"cyberpunk|cyber punk"),
    (
        "Horror",
        r"horror|creepy|haunted|spooky|zombies?|undead|nightmares?|halloween|vampires?|cemetery|graveyards?|crypts?",
    ),
    (
        "Post-apocalyptic",
        r"apocalypse|apocalyptic|wasteland|post apoc",
    ),
    ("Survival", r"survival|survivors?"),
    ("RPG", r"rpg|mmorpg|role playing"),
    (
        "Puzzle",
        r"puzzles?|match 3|match three|jigsaw|word connect|spot the differences|quiz",
    ),
    ("Top Down", r"top ?down"),
    ("First Person", r"first ?person"),
    ("Third Person", r"third ?person"),
    ("Platformer", r"platformer|platforming"),
    (
        "Nature",
        concat!(
            r"nature|grasslands?|maple|hornbeam|alder|beech|hazel|chestnuts?|willow|bush(?:es)?|undergrowth|",
            r"coasts?|reefs?|valleys?|forests?|grass|trees?|vegetation|foliage|leaves|mountains?|meadows?|",
            r"desert|jungle|plants?|flowers?|woodland|biomes?|landscape|islands?|rocks?|wildlife",
        ),
    ),
    ("Forest", r"forests?|woodlands?|jungle|trees?"),
    (
        "Underwater",
        r"underwater|ocean|aquatic|aqua life|sea life|fish|sharks?|whales?|octopus|dolphins?|coral|marine life",
    ),
    (
        "Animals",
        concat!(
            r"animals?|wildlife|fish|sharks?|wolves|wolf|bears?|horses?|cats?|dogs?|birds?|",
            r"insects?|sea life|aqua life|dinosaurs?|fox|crabs?|turtles?|whales?|octopus|dolphins?",
        ),
    ),
    (
        "Creatures",
        r"monsters?|creatures?|dragons?|wyrms?|succubus|orcs?|goblins?|demons?|wyverns?|beasts?|golems?|kraken|dinosaurs?|kaiju",
    ),
    (
        "Urban",
        r"urban|city|cities|streets?|suburbs?|neighbou?rhoods?|downtown",
    ),
    (
        "Architecture",
        concat!(
            r"archviz|architecture|bridges?|cathedrals?|palaces?|(?:clock|watch|medieval|wizard|radio|",
            r"water) towers?|courtyards?|barns?|buildings|building (?:kit|pack|model)|cabins?|houses?|castles?|",
            r"apartments?|temples?|",
            r"villages?|mansions?|taverns?|interiors?",
        ),
    ),
    (
        "Interiors",
        r"interiors?|living space|furniture|apartments?|rooms?|bedrooms?|kitchens?|offices?|classrooms?|hallways?",
    ),
    (
        "Vehicles",
        concat!(
            r"vehicles?|(?:industrial|cargo) ships?|battleships?|aircraft|helicopters?|motorcycles?|suvs?|tanks?|",
            r"submarines?|spaceships?|cars?|karts?|trucks?|bicycles?|trains?|boats?",
        ),
    ),
    ("Isometric", r"isometric"),
    ("Low Poly", r"low ?poly|low polygon|polygon mini"),
    (
        "Stylized",
        r"stylized|stylised|cartoons?|toon|hand painted|cute series|chibi",
    ),
    (
        "Pixel Art",
        r"pixel art|pixel pack|pixel monsters|pixel sprites?|2d pixel",
    ),
    ("Realistic", r"realistic|photorealistic|photo realistic"),
    ("Modular", r"modular|modularity"),
    ("Procedural", r"procedural|procedurally"),
    ("PBR", r"pbr|physically based"),
    ("2D", r"2d|sprites?|tilesets?|pixel art"),
    ("3D", r"3d|fbx|low poly model"),
    ("VR", r"vr|virtual reality|steamvr|oculus|openxr|vrtk"),
    ("Mobile", r"mobile|android|ios"),
    ("URP", r"urp|universal render pipeline"),
    ("HDRP", r"hdrp|high definition render pipeline"),
    (
        "Sound Effects",
        r"sound fx|sfx|sounds?|sound effects?|foley",
    ),
    ("Music", r"music|soundtrack|orchestral"),
    ("Ambient", r"ambience|ambient|atmospheres?|soundscapes?"),
    ("Motion Capture", r"mocap|mo cap|motion capture"),
    (
        "Multiplayer",
        r"multiplayer|networking|online co op|replicated|replication",
    ),
    ("Camera", r"cameras?|cinemachine"),
    (
        "Lighting",
        r"lighting|volumetric light|shadows?|reflections?",
    ),
    ("Particles", r"particles?|particle system"),
    ("Terrain", r"terrains?|heightmaps?|landscape"),
    ("Icons", r"icons?"),
    (
        "Clothing",
        concat!(
            r"clothing|wardrobe|techwear|dress womens|streetwear|apparel|shirts?|jeans?|skirts?|jackets?|pants|",
            r"shorts|loafers?|boots?|shoes?|uniforms?|hats?|sneakers?|sweaters?|hoodies?|sweatshirts?|outfits?|",
            r"costumes?|cloaks?|gloves?|robes?|formal dress|body suit|belts?|blouses?|dresses|hightops|",
            r"flip flops?|oxfords",
        ),
    ),
    ("Hair", r"hair|haircuts?|grooms?|ponytails?|braids?|dreads"),
    ("Armor", r"armou?rs?|chainmail|helmets?"),
    (
        "Props",
        concat!(
            r"props?|furniture|bananas?|bread|fences?|accessories|armchairs?|crates?|barrels?|dinnerware|pottery|",
            r"collectibles?|collectables?|candles?|treasure chest|sofas?|typewriters?",
        ),
    ),
    (
        "Weapons",
        r"weapons?|bullets?|rifles?|submachine guns?|firearms?|katanas?|swords?|bows? and arrows?|turrets?|pistols?|guns?|arsenal|blasters?",
    ),
    (
        "Military",
        r"military|tactical|soldiers?|troopers?|army|combat vehicles?|battle tanks?|ww2|wwii|world war",
    ),
    (
        "Industrial",
        r"industrial|factories|factory|refiner(?:y|ies)|warehouses?|construction sites?|machinery|pipes? and vents?",
    ),
    ("Modern", r"modern|contemporary"),
    ("Gothic", r"gothic|cathedrals?|gargoyles?"),
    (
        "Western",
        r"wild west|old west|cowboys?|western town|saloon",
    ),
    (
        "Ruins",
        r"ruins?|ruined|rubble|abandoned|derelict|destroyed buildings?",
    ),
    (
        "Water",
        r"water|oceans?|seas?|tidal waves?|lakes?|rivers?|waterfalls?|underwater|beaches|beach|reefs?|coasts?|coral|aquatic",
    ),
    (
        "Weather",
        r"weather|rain|storms?|snow|blizzards?|fog|volumetric clouds?|clouds",
    ),
    ("Fire", r"fire|flames?|burning|lava|embers?|fireballs?"),
    (
        "Ice & Snow",
        r"snow|ice|icy|winter|frost|frozen|glaciers?|blizzards?",
    ),
    (
        "Vegetation",
        concat!(
            r"vegetation|foliage|shrubbery|trees?|plants?|flowers?|leaves|grass|ferns?|bush(?:es)?|undergrowth|",
            r"maple|hornbeam|alder|beech|hazel|chestnuts?|willow",
        ),
    ),
    (
        "Combat",
        r"combat|projectiles?|melee|attack|fighting|damage|parry|hit reactions?|swordplay|shooter|battle system",
    ),
    (
        "Movement",
        r"movement|locomotion|parkour|climbing|swimming|running|wall run|footsteps?|jumping|vaulting|mantling",
    ),
    ("Rigged", r"rigged|rigging|skeletal mesh"),
    (
        "Gameplay",
        concat!(
            r"gameplay|interaction system|combat system|inventory|quests?|spawn system|ability system|",
            r"save system|leveling system|dialogue system|attribute system",
        ),
    ),
    ("Inventory", r"inventor(?:y|ies)|item system|loot system"),
    (
        "AI",
        r"behaviou?r trees?|path ?finding|enemy ai|ai (?:system|spawn|behaviou?r|controller|navigation)|artificial intelligence",
    ),
    ("Dialogue", r"dialogues?|dialog system|conversation system"),
    ("Blueprints", r"blueprints?"),
    ("Niagara", r"niagara"),
    ("MetaHuman", r"meta ?humans?"),
    ("Megascans", r"mega ?scans"),
    ("Nanite", r"nanite"),
    (
        "Samples",
        concat!(
            r"sample projects?|demo projects?|gameplay samples?|sample game|starter game|sample scenes?|",
            r"(?:animation|broadcast|crowd|motion design|point cloud|deformer|megascans) sample",
        ),
    ),
    (
        "Editor Tools",
        r"editors?|inspector|editor extensions|editor tools|level design|project cleaner|profilers?|outliner",
    ),
    ("Impacts", r"impacts?|hit effects?|bullet hits?|shockwaves?"),
    ("Explosions", r"explosions?|explosive|detonations?"),
    ("Food", r"food|bananas?|bread|fruits?|vegetables"),
    (
        "Sports",
        r"sports?|basketball|tennis|soccer|football|goalkeepers?|gym",
    ),
    ("Strategy", r"strategy|tower defense|turn based strategy"),
    ("Adventure", r"adventure"),
    (
        "Optimization",
        r"optimi[sz]ation|optimi[sz]ers?|performance|profilers?|culling|object pooling|lod system",
    ),
];

fn patterns(rules: Rules) -> RegexSet {
    RegexSet::new(rules.iter().map(|(_, r)| format!(r"\b(?:{r})\b"))).unwrap()
}
fn details(rules: Rules) -> Vec<Regex> {
    rules
        .iter()
        .map(|(_, r)| Regex::new(&format!(r"\b(?:{r})\b")).unwrap())
        .collect()
}
static TYPE_MATCH: LazyLock<Vec<Regex>> = LazyLock::new(|| details(TYPES));
static TAG_DETAILS: LazyLock<Vec<Regex>> = LazyLock::new(|| details(TAGS));
static TAG_MATCH: LazyLock<RegexSet> = LazyLock::new(|| patterns(TAGS));
static SEPARATORS: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^a-z0-9]+").unwrap());
static WORD_BREAK: LazyLock<Regex> = LazyLock::new(|| Regex::new("([a-z])([A-Z])").unwrap());
fn normalize(s: &str) -> String {
    SEPARATORS
        .replace_all(
            &WORD_BREAK
                .replace_all(s, "$1 $2")
                .to_lowercase()
                .replace('&', " and "),
            " ",
        )
        .trim()
        .to_string()
}

fn tag_key(s: &str) -> String {
    s.to_lowercase().replace([' ', '_', '-'], "")
}

fn paragon_character(publisher: &str, title: &str) -> bool {
    publisher == "epic games"
        && title.starts_with("paragon ")
        && !title
            .split_whitespace()
            .any(|w| matches!(w, "pack" | "packs" | "bundle" | "collection" | "sample"))
}

fn classify<'a>(
    kind: &'a str,
    category: &'a str,
    title: &str,
    labels: &[String],
    publisher: &str,
) -> (&'a str, String) {
    let base = category.split('/').next().unwrap_or_default();
    if !category.is_empty() {
        let refined = match base {
            "Shaders" => "Shader",
            "Complete Projects" => "Template",
            "Editor Extensions" | "Scripting" => "Tool",
            "Textures & Materials" if category.contains("GUI") || category.contains("UI") => "UI",
            _ => kind,
        };
        if refined != "Package" {
            return (refined, format!("Unity category · {category}"));
        }
    }
    if let Some((label_kind, label)) = label_type(labels) {
        if kind == "Package" || kind == label_kind {
            return (label_kind, format!("Unity label · {label}"));
        }
    }
    if kind != "Package" {
        return (kind, "Imported type".to_string());
    }
    for ((name, _), rule) in TYPES.iter().zip(TYPE_MATCH.iter()) {
        if let Some(hit) = rule.find(title) {
            return (name, format!("Title match · {}", hit.as_str()));
        }
    }
    // A collection is a useful fallback only for its original publisher.
    // Explicit formats and subjects above still win for samples, props and scenes.
    if paragon_character(publisher, title) {
        return (
            "Character",
            "Publisher and series · Epic Games / Paragon".into(),
        );
    }
    if publisher == "quixel megascans" {
        let kind = if title
            .split_whitespace()
            .any(|s| matches!(s, "asphalt" | "brick" | "bricks"))
        {
            "Material"
        } else if title
            .split_whitespace()
            .any(|s| matches!(s, "grass" | "bush"))
        {
            "3D Model"
        } else if title
            .split_whitespace()
            .any(|s| matches!(s, "iceland" | "tropical"))
        {
            "Environment"
        } else {
            return ("Package", "Needs review".into());
        };
        return (kind, "Publisher and subject · Quixel Megascans".into());
    }
    ("Package", "Needs review".to_string())
}

// A match can be part of a technical phrase. Check the individual occurrence
// so that e.g. "Behavior Trees for Forest Animals" still gets the Forest tag.
fn relevant_match(text: &str, hit: &regex::Match<'_>) -> bool {
    let before = text[..hit.start()].split_whitespace().next_back();
    let after = text[hit.end()..].split_whitespace().next();
    !matches!(
        (before, hit.as_str(), after),
        (
            Some("behavior" | "behaviour" | "skill" | "dialogue" | "decision"),
            "tree" | "trees",
            _
        ) | (
            Some("world" | "screen" | "local" | "object" | "living"),
            "space",
            _
        ) | (_, "fish", Some("net" | "networking"))
    )
}

pub(crate) fn enrich(v: &mut Value) {
    if !v["unityAccount"].as_bool().unwrap_or(false)
        && v["productId"].as_str().is_none()
        && !v["fabId"].is_string()
    {
        return;
    }
    let name = normalize(v["name"].as_str().unwrap_or_default());
    let category = v["category"].as_str().unwrap_or_default();
    let mut tags: Vec<String> = v["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| i.as_str().map(String::from))
        .collect();
    let publisher = normalize(v["publisher"].as_str().unwrap_or_default());
    let (kind, reason) = classify(
        v["kind"].as_str().unwrap_or("Package"),
        category,
        &name,
        &tags,
        &publisher,
    );
    let kind = kind.to_string();
    let mut inferred = vec![];
    // Setup wizards and product names like "Magic Inspector" often describe utilities.
    // Explicit theme labels remain available even when the product itself is a tool.
    let subject = if kind == "Tool" {
        name.split_whitespace()
            .filter(|word| !matches!(*word, "magic" | "wizard" | "wizards"))
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        name.clone()
    };
    // Match fields independently. A word at the end of a title must never
    // combine with the start of a store label to invent a multi-word tag.
    let mut fields = vec![("Title", subject), ("Category", normalize(category))];
    fields.extend(tags.iter().map(|tag| ("Store label", normalize(tag))));
    if publisher == "quixel megascans" {
        fields.push(("Publisher", "megascans".into()));
    }
    let mut evidence = serde_json::Map::new();
    for (source, text) in fields {
        for i in TAG_MATCH.matches(&text).iter() {
            let label = TAGS[i].0;
            let key = tag_key(label);
            if tags.iter().any(|t| tag_key(t) == key) {
                continue;
            }
            let Some(hit) = TAG_DETAILS[i]
                .find_iter(&text)
                .find(|m| relevant_match(&text, m))
            else {
                continue;
            };
            evidence.insert(label.into(), json!(format!("{source} · {}", hit.as_str())));
            tags.push(label.into());
            inferred.push(label);
        }
    }
    if paragon_character(&publisher, &name)
        && kind == "Character"
        && !tags.iter().any(|t| tag_key(t) == "paragon")
    {
        evidence.insert(
            "Paragon".into(),
            json!("Publisher and series · Epic Games / Paragon"),
        );
        inferred.push("Paragon");
        tags.push("Paragon".into());
    }
    v["tagEvidence"] = Value::Object(evidence);
    v["kind"] = json!(kind);
    v["typeBasis"] = json!(reason);
    v["tags"] = json!(tags);
    v["suggestedTags"] = json!(inferred);
}

/// Apply only the per-product exceptions. A label supplied by the store on a
/// later refresh is never a suggestion, even if it was previously hidden.
pub(crate) fn apply_tag_edits(v: &mut Value, edits: &Value) {
    if !v["tagEvidence"].is_object() {
        return;
    }
    if edits["tags"].is_array() {
        v["automaticTags"] = v["tags"].clone();
        v["suggestedTags"] = json!([]);
        v["tagEvidence"] = json!({});
        return;
    }
    if let Some(hidden) = edits["hiddenSuggestions"].as_array() {
        let suppressed: Vec<_> = hidden
            .iter()
            .filter(|t| {
                t.as_str()
                    .is_some_and(|label| v["tagEvidence"].get(label).is_some())
            })
            .collect();
        for key in ["tags", "suggestedTags"] {
            if let Some(tags) = v[key].as_array_mut() {
                tags.retain(|t| !suppressed.contains(&t));
            }
        }
        v["hiddenSuggestions"] = json!(hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product(name: &str) -> Value {
        json!({"unityAccount":true, "name":name, "kind":"Package", "tags":[]})
    }

    #[test]
    fn classify_by_function_before_subject() {
        for (name, kind) in [
            ("Enchanted Forest · Sound Effects", "Audio"),
            ("Forest Shader", "Shader"),
            ("Character Animation Editor", "Tool"),
            ("Animal Motion Capture", "Animation"),
            ("Space Station GUI", "UI"),
            ("Mobile Puzzle Game Template", "Template"),
            ("Low Poly Mining Tools", "3D Model"),
            ("Medieval Village", "Environment"),
            ("Dragon", "Character"),
            ("Magic Particles", "VFX"),
            ("Rifle Muzzle Flash", "VFX"),
            ("Niagara Spell FX", "VFX"),
            ("Medieval Forest Interaction System", "Tool"),
            ("MetaHuman Denim Jacket", "3D Model"),
            ("Space Station Sound Effects", "Audio"),
            ("Audio Visualizer", "Tool"),
            ("Farming Grasslands Tileset", "Image"),
            ("Coastal School Girls", "Character"),
            ("Tower Defense Pack - Low Poly 3D Art", "3D Model"),
            ("Solar System", "Package"),
            ("ABC - Artful Prefix", "Package"),
        ] {
            let mut a = product(name);
            enrich(&mut a);
            assert_eq!(a["kind"], kind, "{name}");
            assert_eq!(a["typeBasis"] == "Needs review", kind == "Package");
        }
    }

    #[test]
    fn explanations_and_series_are_scoped_to_the_source() {
        let mut a = json!({"fabId":"fixture","name":"MetaHuman Denim Jacket","kind":"Package"});
        enrich(&mut a);
        assert_eq!(a["tagEvidence"]["Clothing"], "Title · jacket");
        assert_eq!(a["tagEvidence"]["MetaHuman"], "Title · meta human");
        let mut b = product("Weather System Low");
        b["tags"] = json!(["Poly", "Arcane", "rain"]);
        enrich(&mut b);
        assert_eq!(b["tagEvidence"]["Magic"], "Store label · arcane");
        assert_eq!(b["tagEvidence"]["Weather"], "Title · weather");
        assert!(b["tagEvidence"]["Low Poly"].is_null());
        for (publisher, name, kind) in [
            ("Epic Games", "Paragon: Example", "Character"),
            ("Other", "Paragon: Example", "Package"),
            ("Epic Games", "Paragon: Sound Pack", "Audio"),
            ("Epic Games", "Paragon: Mixed Pack", "Package"),
            ("Quixel Megascans", "Broken Asphalt", "Material"),
            ("Other", "Broken Asphalt", "Package"),
        ] {
            let mut card =
                json!({"fabId":"fixture","publisher":publisher,"name":name,"kind":"Package"});
            enrich(&mut card);
            assert_eq!(card["kind"], kind, "{publisher} {name}");
            assert_eq!(
                card["tagEvidence"]["Megascans"].is_string(),
                publisher == "Quixel Megascans"
            );
            assert_eq!(
                card["tagEvidence"]["Paragon"].is_string(),
                kind == "Character"
            );
        }
    }

    #[test]
    fn technical_phrases_do_not_imply_themes() {
        for (name, unexpected) in [
            ("Behavior Trees", "Nature"),
            ("Skill Tree", "Forest"),
            ("Living Space", "Space"),
            ("World Space Shader", "Space"),
            ("FishNet Networking", "Underwater"),
            ("Hero Wave", "Water"),
        ] {
            let mut v = product(name);
            enrich(&mut v);
            assert!(v["tagEvidence"][unexpected].is_null(), "{name}");
        }
        let mut v = product("Behavior Trees for Forest Animals");
        enrich(&mut v);
        assert_eq!(v["tagEvidence"]["Forest"], "Title · forest");
        assert_eq!(v["tagEvidence"]["AI"], "Title · behavior trees");
    }

    #[test]
    fn preserve_imported_information_and_avoid_duplicate_tags() {
        let mut a = product("Low-Poly SciFi Village");
        a["tags"] = json!(["Lowpoly", "Shaders", "My project"]);
        enrich(&mut a);
        assert_eq!(a["kind"], "Shader");
        assert_eq!(a["typeBasis"], "Unity label · Shaders");
        assert_eq!(
            a["tags"],
            json!(["Lowpoly", "Shaders", "My project", "Sci-Fi", "Architecture"])
        );
        assert_eq!(a["suggestedTags"], json!(["Sci-Fi", "Architecture"]));
        let mut b = product("Medieval Village");
        b["category"] = json!("Editor Extensions/Utilities");
        b["tags"] = json!(["Shaders"]);
        enrich(&mut b);
        assert_eq!(b["kind"], "Tool");
        let mut c = product("Medieval Village");
        c["kind"] = json!("Audio");
        enrich(&mut c);
        assert_eq!(c["kind"], "Audio");
        assert!(c["tags"].as_array().unwrap().contains(&json!("Fantasy")));
        let mut tool = product("Magic Setup Wizard - Editor Tool");
        tool["tags"] = json!(["World Building"]);
        enrich(&mut tool);
        assert_eq!(tool["suggestedTags"], json!(["Editor Tools"]));
        let mut d = json!({"name":"Dragon","kind":"Package","source":"Local files"});
        let original = d.clone();
        enrich(&mut d);
        assert_eq!(original, d);
    }
}
