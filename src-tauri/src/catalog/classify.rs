//! Non-destructive classification for store products. Rules run on imported fields only.
use regex::{Regex, RegexSet};
use serde_json::{json, Value};
use std::sync::LazyLock;

type Rules = &'static [(&'static str, &'static str)];

// Order matters. A "forest ambience" is audio, and a "terrain editor" is a tool.
const TYPES: Rules = &[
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
            r"complete [a-z]+ game|fundamentals|complete kit|hyper casual|platformer pack|",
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
            r"survivors?|girls?|boys?|lad(?:y|ies)|women|woman|female|male|humans?|npcs?|",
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
            r"hex tiles|2d pack|sprites?|sprite ?sheets?|tilesets?|pixel art|pixel pack|",
            r"2d art|2d backgrounds?|illustrations?|portraits?|tile ?maps?|2d tiles|hand drawn",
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
            r"elves|elven|dwarves|sorcery|spellbook|spellcasting|magic|magical|enchanted|knights?",
        ),
    ),
    (
        "Medieval",
        r"medieval|knights?|castles?|vikings?|stronghold",
    ),
    (
        "Magic",
        r"magical|magic|wizards?|spells?|spellbook|spellcasting|sorcery|mages?|arcane",
    ),
    (
        "Sci-Fi",
        concat!(
            r"sci ?fi|science fiction|futuristic|cyberpunk|spaceships?|",
            r"space (ships?|station|colony|shooter)|robots?|aliens?|mechs?|starships?|cyborgs?",
        ),
    ),
    (
        "Space",
        r"spaceships?|space|stars?|galaxy|planets?|starships?",
    ),
    ("Cyberpunk", r"cyberpunk|cyber punk"),
    (
        "Horror",
        r"horror|creepy|haunted|spooky|zombies?|undead|nightmare",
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
            r"nature|forests?|grass|trees?|vegetation|foliage|leaves|mountains?|meadows?|",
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
        r"monsters?|creatures?|dragons?|orcs?|goblins?|demons?|wyverns?",
    ),
    (
        "Urban",
        r"urban|city|cities|streets?|suburbs?|neighbou?rhoods?|downtown",
    ),
    (
        "Architecture",
        concat!(
            r"archviz|buildings|building (?:kit|pack|model)|architecture|cabins?|houses?|castles?|apartments?|temples?|",
            r"villages?|mansions?|taverns?|interiors?",
        ),
    ),
    (
        "Interiors",
        r"interiors?|furniture|apartments?|living room|bedroom|kitchen",
    ),
    (
        "Vehicles",
        r"vehicles?|spaceships?|cars?|karts?|trucks?|bicycles?|trains?|boats?",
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
    ("Multiplayer", r"multiplayer|networking|online co op"),
    ("Camera", r"cameras?|cinemachine"),
    (
        "Lighting",
        r"lighting|volumetric light|shadows?|reflections?",
    ),
    ("Particles", r"particles?|particle system"),
    ("Terrain", r"terrains?|heightmaps?|landscape"),
    ("Icons", r"icons?"),
];

fn patterns(rules: Rules) -> RegexSet {
    RegexSet::new(rules.iter().map(|(_, r)| format!(r"\b(?:{r})\b"))).unwrap()
}
static TYPE_MATCH: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    TYPES
        .iter()
        .map(|(_, r)| Regex::new(&format!(r"\b(?:{r})\b")).unwrap())
        .collect()
});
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

fn classify<'a>(
    kind: &'a str,
    category: &'a str,
    title: &str,
    labels: &[String],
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
    ("Package", "Needs review".to_string())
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
    let (kind, reason) = classify(
        v["kind"].as_str().unwrap_or("Package"),
        category,
        &name,
        &tags,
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
        name
    };
    let context = format!(
        "{}|{}|{}",
        subject,
        normalize(category),
        tags.iter()
            .map(|t| normalize(t))
            .collect::<Vec<_>>()
            .join("|")
    );
    for i in TAG_MATCH.matches(&context).iter() {
        let label = TAGS[i].0;
        let key = tag_key(label);
        if !tags.iter().any(|t| tag_key(t) == key) {
            tags.push(label.into());
            inferred.push(label);
        }
    }
    v["kind"] = json!(kind);
    v["typeBasis"] = json!(reason);
    v["tags"] = json!(tags);
    v["suggestedTags"] = json!(inferred);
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
            ("ABC - Artful Prefix", "Package"),
        ] {
            let mut a = product(name);
            enrich(&mut a);
            assert_eq!(a["kind"], kind, "{name}");
            assert_eq!(a["typeBasis"] == "Needs review", kind == "Package");
        }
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
        assert_eq!(tool["suggestedTags"], json!([]));
        let mut d = json!({"name":"Dragon","kind":"Package","source":"Local files"});
        let original = d.clone();
        enrich(&mut d);
        assert_eq!(original, d);
    }
}
