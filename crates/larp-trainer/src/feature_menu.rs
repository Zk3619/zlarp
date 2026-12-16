//! Rust feature pages rendered by the normal trainer panel, without C++ UI/FFI.
use crate::{
    lang::tr,
    locate::Game,
    weapons::{self, Loadout},
};
use std::sync::Mutex;

pub type Job = Box<dyn FnOnce() -> String + Send>;
#[derive(Clone)]
pub struct Row {
    pub label: String,
    pub value: String,
    pub help: String,
    pub link: bool,
    action: Action,
}
#[derive(Clone)]
pub struct View {
    pub title: String,
    /// Shared, not copied: a page can hold a few thousand rows (the character list is 2225, the paint catalog 1025), and
    /// the host asks for this every frame. Cloning the rows there meant thousands of string allocations per frame.
    pub rows: std::sync::Arc<Vec<Row>>,
    pub selected: usize,
    pub prompt: Option<String>,
    pub preview: Option<crate::preview::Card>,
}
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
enum Page {
    Guards,
    Remember,
    Bindings,
    Binding(usize),
    Visuals(usize),
    Director,
    Speedometer,
    VehicleMods,
    VehicleShop,
    VehicleShopGroup(usize),
    VehicleShopSlot(u32),
    VehicleShopMore(u32),
    VehicleShopEvery(u32),
    VehicleWheels,
    VehiclePaint,
    /// The game's own paint catalog: one row per paint, in its own slot's colour, chosen by name instead of by
    /// matching an RGB.
    PaintCatalog,
    VehicleSpawn,
    VehiclesSaved,
    VehicleSaved(usize),
    VehicleSavedSlots,
    VehicleSavedSlot(usize),
    VehicleVersions,
    AutoDrive,
    DriveSaved,
    DrivePlaces(Option<usize>),
    World,
    Heat,
    Abilities,
    Loadouts,
    Appearance,
    Inspector,
    PedScenarios(Option<usize>),
    Ped,
    Wardrobe(bool),
    Catalog(bool, usize),
    Worn(bool),
    Archive(crate::appearance::Archive),
    AppearanceSlot(crate::appearance::Archive, usize),
    Looks(u64),
    /// Every character the game has a ped model for that is not an animal, then that character's looks: one row per
    /// character, so the list is as long as "Playable characters" is once the animals are taken out. Carries the model
    /// the page was opened from, so its own looks are the first row.
    LookModels(u64),
    Look(u64, usize),
    Stars,
    Builder,
    Saved(usize),
    Progress,
    Training,
    TrainingLead(usize),
    HashSpawn,
    HashResults,
    HashRecent,
    Weather,
    WeatherGroup(usize),
    Body(usize),
    Bookmarks,
    Bookmark(usize),
    Failsafe,
    Reset,
}
#[derive(Clone)]
enum Action {
    Guard(usize),
    Remember(usize),
    BindingAdd,
    BindingEdit(usize),
    BindingOption(usize,usize),
    Visual(usize),
    Director(usize),
    Speedometer(usize),
    VehicleMod(bool,usize),
    PaintCatalog,
    PaintItem(u32,u32),
    /// Types the primary (`false`) or secondary (`true`) colour instead of stepping it five at a time.
    VehiclePaintRgb(bool),
    VehicleShopGroup(usize),
    VehicleShopSlot(u32),
    VehicleShopFit(u32, u32, bool),
    VehicleShopStock,
    VehicleShopUpgrade,
    VehicleShopRandom,
    VehicleShopEverything,
    VehicleShopSearch(u32),
    VehicleShopBulletproof,
    VehicleShopFixTyres,
    VehicleSpawn(usize),
    VehicleDeleteCurrent,
    VehicleDeleteLast,
    VehicleDeleteAll,
    VehicleCapture,
    VehicleSavedAction(usize,u8),
    VehicleSavedSlotAction(usize,u8),
    VehicleSavedSave,
    VehicleSavedMore,
    VehicleVersion(u64, String, u32),
    VehiclePreset(i32),
    Drive(usize),
    DriveSaved(usize),
    DrivePlace(usize),
    DriveSearch,
    World(usize),
    Heat(usize),
    Ability(usize),
    WardrobeFilter,
    BodyControl(usize),
    WearLookOption(u8),
    Scan,
    InspectorOption(usize),
    InspectorCycle(i32),
    InspectorAimed,
    PedScenario(u32),
    Ped(usize),
    PedAction(usize),
    Clothing(bool),
    ClothingAction(bool, u8),
    Wear(bool, usize),
    TakeOff(bool, u32),
    Worn(bool),
    AppearancePage(Page),
    Capture(crate::appearance::Archive, Option<usize>, u8),
    AppearanceApply(crate::appearance::Archive, usize, u8),
    AppearanceRename(crate::appearance::Archive, usize),
    AppearanceDelete(crate::appearance::Archive, usize),
    AppearanceMore(crate::appearance::Archive),
    LookModel(u8),
    LooksOf(u64),
    LookApply(u64, usize, u8),
    Star(u64, usize),

    Builder,
    Current,
    Apply(Loadout, bool),
    Saved(usize),
    Slot(usize),
    SaveBuilder,
    SaveChanges,
    FromCurrent,
    Clear,
    Edit,
    Overwrite,
    Rename,
    Delete,
    Info,
    Profile(usize),
    Score(usize),
    ProfileLock(usize),
    Relation,
    SetRelation,
    RelationLock,
    TrainingLead(usize),
    TrainingLevel(usize, usize),
    TrainingSessions(usize, usize),
    TrainingPoints(usize, usize),
    TrainingLock(usize, usize),
    TrainingMaxOut(usize),
    HashText,
    HashKind,
    HashSpawnVehicle,
    HashSpawnPed,
    HashBecome,
    HashSpawnObject,
    HashWear,
    HashTakeOff,
    HashWearSelected,
    HashFitPart,
    HashGiveWeapon,
    HashApplyPreset,
    HashFreeze,
    HashDeleteLast,
    HashDeleteAll,
    HashClear,
    HashOpenResults,
    HashOpenRecent,
    HashClearRecent,
    HashLoadResult(usize),
    HashLoadRecent(usize),
    HashOpenClothing,
    Failsafe(u8),
    Reset(u8),
    WeatherGroup(usize),
    Weather(crate::weather::Edit),
    BodyPage(usize),
    Body(crate::bodyshape::Edit),
    Bookmark(usize),
    SavePlace(bool),
    RenamePlace(usize),
    ReplacePlace(usize),
    DeletePlace(usize),
    Travel(usize),
    UndoTravel,
    Coordinates,
}
#[derive(Clone, Copy)]
enum Edit {
    Vehicle(Option<usize>,bool),
    SavedName(usize),
    DriveSearch,
    PartSearch(u32),
    Appearance(crate::appearance::Archive, Option<usize>, u8),
    AppearanceRename(crate::appearance::Archive, usize),
    PaintRgb(bool),

    Current,
    Builder,
    Rename(usize),
    Place(Option<usize>, bool),
    PlaceRename(usize),
    Coordinates,
    TrainingPoints(usize, usize, i32),
    HashText,
}
struct Panel {
    title: String,
    page: Page,
    stack: Vec<(Page, usize)>,
    selected: usize,
    rows: std::sync::Arc<Vec<Row>>,
    slots: [u32; 6],
    editing: Option<usize>,
    text: Option<(Edit, String)>,
    profiles: [usize; 2],
    scores: [f32; 2],
    relation: i32,
    delete: Option<std::time::Instant>,
    /// The mod shop's cache generation this page was built from: the page is rebuilt when it moves, so a value the
    /// script thread had to look up (a part's colour, a model's other parts) appears without pressing anything.
    shop_gen: u64,
}
static DRIVE_QUERY:Mutex<String>=Mutex::new(String::new());
static PART_QUERY:Mutex<String>=Mutex::new(String::new());
/// The model whose Versions page is open: picked in the Spawner, `None` for the vehicle you are in.
static VERSIONS:Mutex<Option<u64>>=Mutex::new(None);
/// The model the Versions page resolved when it was built, for its preview card: the card is drawn from
/// `view()`, which must not ask the game anything (that call waits for the script thread).
static VERSIONS_SHOWN:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
static PANEL: Mutex<Option<Panel>> = Mutex::new(None);
/// Characters a text box takes (typed or pasted), matching Kerosene's `kTextMax`.
const TEXT_MAX: usize = 40;
static LOOK_COUNTS: Mutex<std::collections::BTreeMap<u64, usize>> =
    Mutex::new(std::collections::BTreeMap::new());
static INVENTORY: Mutex<Vec<u32>> = Mutex::new(Vec::new());
const SLOT_KIND: [usize; 6] = [0, 0, 1, 1, 2, 3];
const SLOT_NAMES: [&str; 6] = [
    "Long Gun 1",
    "Long Gun 2",
    "Handgun 1",
    "Handgun 2",
    "Melee",
    "Throwable",
];
fn row(name: &str, value: String, action: Action, link: bool) -> Row {
    Row {
        label: crate::lang::text(name),
        value,
        help: String::new(),
        action,
        link,
    }
}
fn info_row(rows: &mut Vec<Row>, name: &'static str, help: &'static str, value: String) {
    let mut r = row(name, value, Action::Info, false);
    r.help = tr(help).into();
    rows.push(r);
}
fn describe(hashes: &[u32]) -> String {
    hashes
        .iter()
        .map(|h| weapons::weapon_name(*h))
        .collect::<Vec<_>>()
        .join(", ")
}
impl Panel {
    fn page_title(&self) -> String {
        match self.page {
            Page::Guards=>tr("Bodyguards").into(),
            Page::Remember=>tr("Remember Options").into(),
            Page::Bindings => tr("Key Bindings").into(),
            Page::Binding(_) => tr("Key Binding").into(),
            Page::Visuals(i) => tr(crate::visuals::PAGES[i]).into(),
            Page::Speedometer => tr("Speedometer").into(),
            Page::Director => tr("Creator & Freecam").into(),
            Page::VehicleMods => tr("Vehicle Modifications").into(),
            Page::VehicleShop => tr("Mod Shop").into(),
            Page::VehicleShopGroup(i) => crate::vehicle_shop::GROUPS.get(i).map_or_else(||tr("Mod Shop").into(),|s|tr(s).into()),
            Page::VehicleShopSlot(s) | Page::VehicleShopMore(s) | Page::VehicleShopEvery(s) => crate::vehicle_shop::slot_name(s),
            Page::VehicleWheels => tr("Wheels & Tires").into(),
            Page::VehiclesSaved => tr("Captured Vehicles").into(),
            Page::VehicleSavedSlots => tr("Saved Vehicles").into(),
            Page::VehicleSavedSlot(i) => crate::vehicle_saved::label(i),
            Page::VehicleVersions => tr("Versions").into(),
            Page::VehicleSaved(i) => crate::vehicle_archive::list().get(i).map_or_else(||tr("Captured Vehicles").into(),|r|r.name.clone()),
            Page::VehicleSpawn => tr("Vehicle Spawning").into(),
            Page::VehiclePaint => tr("Paint").into(),
            Page::PaintCatalog => tr("Paint Catalog").into(),
            Page::AutoDrive => tr("Auto Drive").into(),
            Page::DriveSaved => tr("Drive to Saved Location").into(),
            Page::DrivePlaces(_) => tr("Drive to a Place").into(),
            Page::World => tr("World Controls").into(),
            Page::Heat => tr("Heat").into(),
            Page::Abilities => tr("Health & Movement").into(),
            Page::Inspector => tr("NPC Inspector").into(),
            Page::PedScenarios(Some(i)) => if i==usize::MAX{tr("Addons").into()}else{crate::scenarios::group_label(i)},
            Page::PedScenarios(None) => tr("Scenarios").into(),
            Page::Ped => tr("Selected Ped").into(),
            Page::Wardrobe(_) => tr("Clothing").into(),
            Page::Catalog(_, i) => crate::wardrobe::categories()
                .get(i)
                .map_or(String::new(), |n| tr(n).into()),
            Page::Worn(_) => tr("Currently Worn").into(),
            Page::Appearance => tr("Clothing & Character Looks").into(),
            Page::Archive(a) => tr(a.title()).into(),
            Page::AppearanceSlot(a, i) => crate::appearance::list(a)
                .get(i)
                .and_then(|x| x.as_ref())
                .map_or_else(|| tr("Empty").into(), crate::appearance::label),
            Page::Looks(_) => tr("Character Looks").into(),
            Page::LookModels(_) => tr("Characters").into(),
            Page::Look(_, i) => format!("{} {i}", tr("Look")),
            Page::Stars => tr("Saved Character Looks").into(),
            Page::Loadouts => tr("Loadouts").into(),
            Page::Builder => tr("Build a Loadout").into(),
            Page::Saved(i) => weapons::saved_loadouts()
                .get(i)
                .map_or_else(|| tr("Loadout").into(), |l| l.name.clone()),
            Page::Progress => tr("Criminal Profile & Relationship").into(),
            Page::Training => tr("Training Levels").into(),
            Page::TrainingLead(who) => tr(crate::training::NAMES[who]).into(),
            Page::HashSpawn => tr("Spawn by Hash").into(),
            Page::HashResults => tr("Search Results").into(),
            Page::HashRecent => tr("Recent").into(),
            Page::Weather => tr("Weather").into(),
            Page::WeatherGroup(i) => tr(crate::weather::GROUPS[i]).into(),
            Page::Failsafe => tr("Restore Character (Failsafe)").into(),
            Page::Reset => tr("Reset Kerosene").into(),
            Page::Bookmarks => tr("Saved Locations").into(),
            Page::Bookmark(i) => crate::bookmarks::list()
                .get(i)
                .map_or_else(|| tr("Bookmark").into(), |m| m.name.clone()),
            Page::Body(i) => tr(crate::bodyshape::title(i)).into(),
        }
    }
    fn load_slots(&mut self, hashes: &[u32]) {
        self.slots = [0; 6];
        let want = weapons::plan_loadout(hashes);
        let mut used = [0; 5];
        for (i, &k) in SLOT_KIND.iter().enumerate() {
            if let Some(&h) = want[k].get(used[k]) {
                self.slots[i] = h;
                used[k] += 1;
            }
        }
    }
    fn loadout(&self) -> Loadout {
        Loadout {
            name: tr("Loadout").into(),
            weapons: self.slots.iter().copied().filter(|h| *h != 0).collect(),
        }
    }
    fn push(&mut self, page: Page) {
        self.stack.push((self.page, self.selected));
        self.page = page;
        self.selected = 0;
        self.delete = None;
        training_page(page);
    }
    fn rebuild(&mut self) {
        let mut rows = Vec::new();
        match self.page {
            Page::Guards=>{for(i,(name,value))in crate::bodyguards::rows().into_iter().enumerate(){rows.push(row(name,value,if i>=16{Action::Info}else{Action::Guard(i)},false));}}
            Page::Remember=>{for(i,(name,value))in crate::remember::rows().into_iter().enumerate(){rows.push(row(name,value,Action::Remember(i),false));}}
            Page::Bindings => {rows.push(row("Add Binding",format!("{} / 30",crate::bindings::list().len()),Action::BindingAdd,false));for(i,b)in crate::bindings::list().iter().enumerate(){rows.push(row(&format!("{}  {}",crate::bindings::input_name(b),crate::lang::text(&b.title)),String::new(),Action::BindingEdit(i),true));}}
            Page::Binding(i) => {for(a,(name,value))in crate::bindings::rows(i).into_iter().enumerate(){rows.push(row(name,value,Action::BindingOption(i,a),false));}}

            Page::Visuals(page) => {for(name,value,i)in crate::visuals::rows(page){rows.push(row(name,value,Action::Visual(i),false));}if page==0{for i in 1..9{rows.push(row(crate::visuals::PAGES[i],String::new(),Action::AppearancePage(Page::Visuals(i)),true));}}if page==6{for i in 9..18{rows.push(row(crate::visuals::PAGES[i],String::new(),Action::AppearancePage(Page::Visuals(i)),true));}}}

            Page::Speedometer => {for(i,(name,value))in crate::speedometer::rows().into_iter().enumerate(){rows.push(row(name,value,if i==3||i==5{Action::Info}else{Action::Speedometer(i)},false));}}
            Page::Director => {for(i,(name,value))in crate::director::rows().into_iter().enumerate(){rows.push(row(name,value,if i==5{Action::Info}else{Action::Director(i)},false));}}
            Page::VehiclesSaved => {rows.push(row("Capture Current Vehicle",String::new(),Action::VehicleCapture,false));for(i,v)in crate::vehicle_archive::list().into_iter().enumerate(){rows.push(Row{label:v.name,value:format!("{} {}",v.items.len(),tr("Parts")),help:String::new(),link:true,action:Action::AppearancePage(Page::VehicleSaved(i))});}}
            Page::VehicleSavedSlots => {
                rows.push(row("Save Current As", format!("{} / {}", crate::vehicle_saved::used(), crate::vehicle_saved::count()), Action::VehicleSavedSave, false));
                for i in 0..crate::vehicle_saved::count() {
                    rows.push(row(&crate::vehicle_saved::label(i), crate::vehicle_saved::value(i), Action::AppearancePage(Page::VehicleSavedSlot(i)), true));
                }
                rows.push(row("Add More Slots", crate::vehicle_saved::count().to_string(), Action::VehicleSavedMore, false));
            }
            Page::VehicleSavedSlot(i) => {
                for (a,name) in ["Spawn Vehicle","Put On This Vehicle","Overwrite with Current Vehicle","Rename","Delete"].into_iter().enumerate() {
                    rows.push(row(name, String::new(), Action::VehicleSavedSlotAction(i,a as u8), false));
                }
            }
            Page::VehicleSaved(i) => {for(a,name)in ["Spawn Vehicle","Overwrite with Current Vehicle","Rename","Delete"].into_iter().enumerate(){rows.push(row(name,String::new(),Action::VehicleSavedAction(i,a as u8),false));}}
            Page::VehicleSpawn => {for(i,(name,value))in crate::vehicle_spawn::rows().into_iter().enumerate(){rows.push(row(name,value,Action::VehicleSpawn(i),false));}
                if crate::vehicle_shop::in_vehicle() {
                    rows.push(row("Versions of This Vehicle", String::new(), Action::AppearancePage(Page::VehicleVersions), true));
                }
                rows.push(row("Delete Last Spawned", String::new(), Action::VehicleDeleteLast, false));
                rows.push(row("Delete All Spawned", crate::spawn::SPAWNED_VEHICLES.lock().unwrap().len().to_string(), Action::VehicleDeleteAll, false));}
            Page::VehicleVersions => {
                // Every kit of the model and every preset of each, from the game files: a kit is a version the game sells
                // (Police Lowline, Stanier G2 Taxi...); its presets differ by paint, trim, livery or department. The model
                // is the one picked in the Spawner (Right on a vehicle, Kerosene 0.11.1), else the vehicle you are in.
                let picked = *VERSIONS.lock().unwrap();
                let key = picked.unwrap_or_else(crate::vehicle_shop::model_key);
                VERSIONS_SHOWN.store(key,std::sync::atomic::Ordering::Relaxed);
                if key == 0 {
                    rows.push(row("Get in a vehicle", String::new(), Action::Info, false));
                } else {
                    let name = crate::car::model_key_name(key).unwrap_or_default();
                    let title = crate::car::vehicle_label(key).map_or_else(|| format!("{key:016X}"), |n| crate::lang::text(n));
                    rows.push(row(&format!("{} ({})", title, tr("as the game makes it")), String::new(), Action::VehicleVersion(key, title.clone(), 0), false));
                    let mut total = 0;
                    for (k, kit) in crate::vehicle_shop::kits_of(name).iter().enumerate() {
                        if kit.presets.is_empty() { continue; }
                        let mut name = if kit.name.is_empty() { format!("{} ({} {})", title, tr("Version"), k + 1) } else { crate::lang::text(kit.name) };
                        if k > 0 && name == title { name = format!("{} ({} {})", title, tr("Version"), k + 1); }
                        for (p, preset) in kit.presets.iter().enumerate() {
                            let label = if kit.presets.len() == 1 { name.clone() } else { format!("{name} {}", p + 1) };
                            rows.push(row(&label, format!("{:08X}", kit.kit), Action::VehicleVersion(key, label.clone(), *preset), false));
                            total += 1;
                        }
                    }
                    if total == 0 {
                        rows.push(row("No presets", String::new(), Action::Info, false));
                    }
                }
            }
            Page::VehicleShop => {
                if !crate::vehicle_shop::in_vehicle() {
                    rows.push(row("Get in a vehicle",String::new(),Action::Info,false));
                } else {
                    // Which car is being changed, and how much the game lists for it.
                    rows.push(row(&crate::vehicle_shop::car_name(), format!("{} {}", crate::vehicle_shop::slot_count(), tr("slots")), Action::Info, false));
                    rows.push(row("Full Upgrade",String::new(),Action::VehicleShopUpgrade,false));
                    rows.push(row("Back to Stock",String::new(),Action::VehicleShopStock,false));
                    rows.push(row("Random Look",String::new(),Action::VehicleShopRandom,false));
                    for (i,g) in crate::vehicle_shop::GROUPS.iter().enumerate() {
                        let n = crate::vehicle_shop::slots(i).len();
                        if n==0 && !crate::vehicle_shop::everything() { continue; }
                        let page = if i==crate::vehicle_shop::wheels_group() { Page::VehicleWheels } else { Page::VehicleShopGroup(i) };
                        rows.push(row(g, n.to_string(), Action::AppearancePage(page), true));
                    }
                    rows.push(row("Show Every Slot", tr(if crate::vehicle_shop::everything(){"On"}else{"Off"}).into(), Action::VehicleShopEverything, false));
                }
            }
            Page::VehicleWheels => {
                if crate::vehicle_shop::in_vehicle() {
                    rows.push(row(&crate::vehicle_shop::car_name(), String::new(), Action::Info, false));
                }
                rows.push(row("Bulletproof Tires", tr(if crate::vehicle_shop::bulletproof(){"On"}else{"Off"}).into(), Action::VehicleShopBulletproof, false));
                rows.push(row("Fix Tires", String::new(), Action::VehicleShopFixTyres, false));
                rows.push(row("Show Every Slot", tr(if crate::vehicle_shop::everything(){"On"}else{"Off"}).into(), Action::VehicleShopEverything, false));
                let mut unnamed = 0;
                let slots = crate::vehicle_shop::slots(crate::vehicle_shop::wheels_group());
                crate::vehicle_shop::warm_slots(&slots);
                for s in slots {
                    let value = crate::vehicle_shop::current(s).map_or_else(||String::new(),|i| crate::vehicle_shop::label(s,i,&mut unnamed));
                    rows.push(row(&crate::vehicle_shop::slot_name(s), value, Action::VehicleShopSlot(s), true));
                }
            }
            Page::VehicleShopGroup(group) => {
                let mut unnamed = 0;
                let slots = crate::vehicle_shop::slots(group);
                crate::vehicle_shop::warm_slots(&slots);
                for s in slots {
                    let value = crate::vehicle_shop::current(s).map_or_else(||String::new(),|i| crate::vehicle_shop::label(s,i,&mut unnamed));
                    rows.push(row(&crate::vehicle_shop::slot_name(s), value, Action::VehicleShopSlot(s), true));
                }
                if rows.is_empty() {
                    rows.push(row("Nothing here", String::new(), Action::Info, false));
                }
            }
            Page::VehicleShopSlot(slot) => {
                let mut unnamed = 0;
                crate::vehicle_shop::warm_slots(&[slot]);
                if let Some(own) = crate::vehicle_shop::stock_of(slot) {
                    rows.push(row(&format!("{}: {}",tr("Stock"),crate::vehicle_shop::label(slot,own,&mut unnamed)), String::new(), Action::VehicleShopFit(slot,own,true), false));
                }
                let empty = crate::vehicle_shop::current(slot) == Some(0);
                rows.push(row("Remove", tr(if empty {"Empty"}else{""}).into(), Action::VehicleShopFit(slot,0,false), false));
                // Named parts first (in the game's order), then colours, then the model's own parts with no name.
                let mut parts = crate::vehicle_shop::listed(slot);
                parts.sort_by_key(|item| crate::vehicle_shop::label_rank(*item));
                for item in parts {
                    let value = if crate::vehicle_shop::current(slot)==Some(item) { tr("Fitted").into() } else { String::new() };
                    rows.push(row(&crate::vehicle_shop::label(slot,item,&mut unnamed), value, Action::VehicleShopFit(slot,item,false), false));
                }
                let more = crate::vehicle_shop::more_count(slot);
                if crate::vehicle_shop::listed(slot).is_empty() {
                    // Nothing the shop sells here: the model's other versions' parts right on the page, else the whole
                    // game's list for the slot, so the page is never empty.
                    for item in crate::vehicle_shop::more_parts(slot) {
                        rows.push(row(&crate::vehicle_shop::label(slot,item,&mut unnamed), String::new(), Action::VehicleShopFit(slot,item,true), false));
                    }
                    if more==0 {
                        for item in crate::vehicle_shop::every_part(slot,"").into_iter().take(300) {
                            rows.push(row(&crate::vehicle_shop::label(slot,item,&mut unnamed), String::new(), Action::VehicleShopFit(slot,item,true), false));
                        }
                    }
                } else if more>0 {
                    rows.push(row("Parts for This Vehicle", more.to_string(), Action::AppearancePage(Page::VehicleShopMore(slot)), true));
                }
                rows.push(row("Every Part in the Game", String::new(), Action::AppearancePage(Page::VehicleShopEvery(slot)), true));
            }
            Page::VehicleShopMore(slot) => {
                let mut unnamed = 0;
                crate::vehicle_shop::warm_slots(&[slot]);
                for item in crate::vehicle_shop::more_parts(slot) {
                    rows.push(row(&crate::vehicle_shop::label(slot,item,&mut unnamed), String::new(), Action::VehicleShopFit(slot,item,true), false));
                }
                if rows.is_empty() {
                    rows.push(row("Nothing here", String::new(), Action::Info, false));
                }
            }
            Page::VehicleShopEvery(slot) => {
                let mut unnamed = 0;
                let query = PART_QUERY.lock().unwrap().clone();
                rows.push(row("Search...", if query.is_empty(){tr("(type)").into()}else{format!("\"{query}\"")}, Action::VehicleShopSearch(slot), false));
                match crate::vehicle_shop::catalog_state() {
                    -1 => rows.push(row("Catalog", tr("The game's mod item catalog is read from memory: build 1.0.2.1 only.").into(), Action::Info, false)),
                    1 | 3 => rows.push(row("Reading the game's catalog...", format!("{}%",crate::vehicle_shop::catalog_progress()), Action::Info, false)),
                    _ => {
                        let items = crate::vehicle_shop::every_part(slot,&query);
                        if items.is_empty() {
                            rows.push(row("No parts", String::new(), Action::Info, false));
                        }
                        for item in items.into_iter().take(800) {
                            let value = if crate::vehicle_shop::current(slot)==Some(item) { tr("Fitted").into() } else { String::new() };
                            rows.push(row(&crate::vehicle_shop::label(slot,item,&mut unnamed), value, Action::VehicleShopFit(slot,item,true), false));
                        }
                    }
                }
            }
            Page::VehicleMods | Page::VehiclePaint => {let paint=matches!(self.page,Page::VehiclePaint);if !paint{rows.push(row("Captured Vehicles",String::new(),Action::AppearancePage(Page::VehiclesSaved),true));rows.push(row("Previous Preset",String::new(),Action::VehiclePreset(-1),false));rows.push(row("Next Preset",String::new(),Action::VehiclePreset(1),false));rows.push(row("Vehicle Spawning",String::new(),Action::AppearancePage(Page::VehicleSpawn),true));rows.push(row("Mod Shop",String::new(),Action::AppearancePage(Page::VehicleShop),true));rows.push(row("Saved Vehicles",format!("{} / {}",crate::vehicle_saved::used(),crate::vehicle_saved::count()),Action::AppearancePage(Page::VehicleSavedSlots),true));rows.push(row("Paint",String::new(),Action::AppearancePage(Page::VehiclePaint),true));}for(i,(name,value))in crate::vehicle_custom::rows(paint).into_iter().enumerate(){rows.push(row(name,value,if paint&&i==11{Action::PaintCatalog}else{Action::VehicleMod(paint,i)},false));}
                // A paint the game has may need 201, which stepping five at a time never lands on: these two take it typed.
                if paint{for(secondary,label)in[(false,"Type Primary RGB"),(true,"Type Secondary RGB")]{let rgb=crate::vehicle_custom::paint_rgb_at(secondary);rows.push(row(label,format!("{}, {}, {}",rgb[0],rgb[1],rgb[2]),Action::VehiclePaintRgb(secondary),false));}}
                if !paint{rows.push(row("Delete Current Vehicle",String::new(),Action::VehicleDeleteCurrent,false));}}
            Page::PaintCatalog => {
                // One row per paint the game's catalog holds (1025 of them on this build), named by its colour and
                // its slot, so a paint is chosen by name instead of by stepping an RGB until it matches.
                let paints = crate::vehicle_custom::catalog_paints();
                if paints.is_empty() {
                    rows.push(row(
                        "The game's paint catalog can't be read on this build",
                        String::new(),
                        Action::Info,
                        false,
                    ));
                }
                for (slot, hash, rgb) in paints {
                    rows.push(row(
                        &format!(
                            "{}  #{:02X}{:02X}{:02X}",
                            crate::vehicle_shop::colour_words(rgb[0], rgb[1], rgb[2]),
                            rgb[0],
                            rgb[1],
                            rgb[2]
                        ),
                        crate::vehicle_shop::slot_name(slot),
                        Action::PaintItem(slot, hash),
                        false,
                    ));
                }
            }
            Page::AutoDrive => {for(i,(name,value))in crate::autodrive::rows().into_iter().enumerate(){rows.push(row(name,value,Action::Drive(i),false));}rows.push(row("Drive to Saved Location",String::new(),Action::AppearancePage(Page::DriveSaved),true));rows.push(row("Drive to a Place",String::new(),Action::AppearancePage(Page::DrivePlaces(None)),true));}
            Page::DriveSaved => {for(i,m)in crate::bookmarks::list().into_iter().enumerate(){rows.push(Row{label:m.name,value:format!("{:.0}, {:.0}",m.p[0],m.p[1]),help:String::new(),link:false,action:Action::DriveSaved(i)});}}
            Page::DrivePlaces(region) => {let places=crate::menu::landmark_rows();let mut regions:Vec<_>=places.iter().map(|p|p.region.clone()).collect();regions.sort();regions.dedup();let query=DRIVE_QUERY.lock().unwrap().to_lowercase();rows.push(row("Search Places",query.clone(),Action::DriveSearch,false));if region.is_none()&&query.is_empty(){for(i,n)in regions.iter().enumerate(){rows.push(row(n,String::new(),Action::AppearancePage(Page::DrivePlaces(Some(i))),true));}}else{for(i,p)in places.iter().enumerate().filter(|(_,p)|region.is_none_or(|i|regions.get(i)==Some(&p.region))&&(query.is_empty()||format!("{} {}",p.name,crate::lang::text(&p.name)).to_lowercase().contains(&query))){rows.push(row(&p.name,p.region.clone(),Action::DrivePlace(i),false));}}}
            Page::World => {for(i,(name,value))in crate::world_controls::rows().into_iter().enumerate(){rows.push(row(name,value,Action::World(i),false));}}
            Page::Heat => {for (i,(name,value))in crate::heat::rows().into_iter().enumerate(){rows.push(row(name,value,Action::Heat(i),false));}}
            Page::Abilities => { for (i,(name,value)) in crate::abilities::rows().into_iter().enumerate(){rows.push(row(name,value,Action::Ability(i),false));} }
            Page::Inspector => {
                let (scan,radius,marker,lock)=crate::inspector::options();
                for (i,name,value) in [(0,"Auto Scan",tr(if scan{"On"}else{"Off"}).into()),(1,"Scan Radius",format!("{radius} m")),(2,"3D Selection Marker",tr(if marker{"On"}else{"Off"}).into()),(3,"Lock Tasks",tr(if lock{"On"}else{"Off"}).into())] {rows.push(row(name,value,Action::InspectorOption(i),false));}
                rows.push(row("Next Ped",String::new(),Action::InspectorCycle(1),false));
                rows.push(row("Previous Ped",String::new(),Action::InspectorCycle(-1),false));
                rows.push(row("Select Aimed Ped",String::new(),Action::InspectorAimed,false));
                rows.push(row("Scan Nearby Peds", String::new(), Action::Scan, false));
                for (i, p) in crate::inspector::list().iter().enumerate() {
                    rows.push(Row {
                        label: p.name.clone(),
                        value: format!("{:.1} m", p.distance),
                        help: String::new(),
                        link: true,
                        action: Action::Ped(i),
                    });
                }
            }
            Page::PedScenarios(None) => {if crate::menu::scenario_rows().iter().any(|s|!s.bundled){rows.push(row("Addons",String::new(),Action::AppearancePage(Page::PedScenarios(Some(usize::MAX))),true));}for (i,_) in crate::scenarios::GROUPS.iter().enumerate(){rows.push(Row{label:crate::scenarios::group_label(i),value:String::new(),help:String::new(),link:true,action:Action::AppearancePage(Page::PedScenarios(Some(i)))});}}
            Page::PedScenarios(Some(group)) => {for s in crate::menu::scenario_rows().iter().filter(|s|s.group==group){rows.push(Row{label:if s.bundled{crate::scenarios::all().iter().find(|x|x.hash==s.hash).map_or_else(||s.name.clone(),crate::scenarios::label)}else{s.name.clone()},value:String::new(),help:String::new(),link:false,action:Action::PedScenario(s.hash)});}}
            Page::Ped => {
                rows.push(row("Weapon Set",crate::inspector::weapon_set(),Action::InspectorOption(4),false));
                for (i, name) in crate::inspector::ACTIONS.iter().enumerate() {
                    rows.push(row(name, String::new(), Action::PedAction(i), false));
                }
                rows.push(row("Scenarios",String::new(),Action::AppearancePage(Page::PedScenarios(None)),true));
                rows.push(row("Clothing", String::new(), Action::Clothing(true), true));
                rows.push(row(
                    "Character Looks",
                    String::new(),
                    Action::LookModel(2),
                    true,
                ));
                rows.push(row(
                    "Save NPC Inspector's Ped",
                    String::new(),
                    Action::Capture(crate::appearance::Archive::Npcs, None, 2),
                    false,
                ));
            }
            Page::Wardrobe(npc) => {
                crate::wardrobe::want_gender();
                rows.push(row("Gender Filter", crate::wardrobe::filter_label().into(), Action::WardrobeFilter, false));
                rows.push(row(
                    "Currently Worn",
                    String::new(),
                    Action::Worn(npc),
                    true,
                ));
                if !npc {
                    let mut r = row("Wear by Hash", String::new(), Action::HashOpenClothing, true);
                    r.help = tr(
                        "Any piece by its item hash (0x8AB4E6C3) or name, listed here or not: Spawner > Spawn by Hash, on Clothing & Accessory.",
                    )
                    .into();
                    rows.push(r);
                }
                for (name, a) in [
                    ("Take Off Everything", 0),
                    ("Stay Undressed", 1),
                    ("Put Clothes Back", 2),
                ] {
                    rows.push(row(
                        name,
                        String::new(),
                        Action::ClothingAction(npc, a),
                        false,
                    ));
                }
                for (i, name) in crate::wardrobe::categories().iter().enumerate() {
                    rows.push(row(
                        name,
                        String::new(),
                        Action::AppearancePage(Page::Catalog(npc, i)),
                        true,
                    ));
                }
            }
            Page::Catalog(npc, cat) => {
                // The filter lives here too: the page it changes is this one, and it was three levels up.
                crate::wardrobe::want_gender();
                rows.push(row("Gender Filter", crate::wardrobe::filter_label().into(), Action::WardrobeFilter, false));
                let worn = crate::wardrobe::worn();
                for (i, item) in crate::wardrobe::items()
                    .iter()
                    .enumerate()
                    .filter(|(_, it)| it.category == cat && crate::wardrobe::visible(it, npc))
                {
                    rows.push(Row {
                        label: crate::wardrobe::label(item),
                        value: if worn.iter().any(|p| p.item == item.id) {
                            tr("On").into()
                        } else {
                            String::new()
                        },
                        help: format!(
                            "{} / {:08X}",
                            tr(match item.gender {
                                1 => "Male",
                                2 => "Female",
                                _ => "Any",
                            }),
                            item.id
                        ),
                        link: false,
                        action: Action::Wear(npc, i),
                    });
                }
            }
            Page::Worn(npc) => {
                for piece in crate::wardrobe::worn() {
                    rows.push(Row {
                        label: crate::wardrobe::item_label(piece.item),
                        value: crate::metaped::category(piece.cat),
                        help: tr("Take Off").into(),
                        link: false,
                        action: Action::TakeOff(npc, piece.item),
                    });
                }
            }
            Page::Appearance => {
                let options=crate::swap::options();
                for(i,name)in ["Phone Guard", "Fight Like Your Character", "Copy Flags (EXP)"].into_iter().enumerate(){rows.push(row(name,tr(if options[i]{"On"}else{"Off"}).into(),Action::BodyControl(i),false));}
                let (keep, matching) = crate::wearlook::options();
                for (name, value, i) in [
                    ("Keep It On", if keep { "On" } else { "Off" }, 0),
                    ("Match Their Body", if matching { "On" } else { "Off" }, 1),
                    ("Wear Again", "", 2),
                    ("Restore Original Character", "", 3),
                ] {
                    rows.push(row(
                        name,
                        tr(value).into(),
                        Action::WearLookOption(i),
                        false,
                    ));
                }

                rows.push(row(
                    "Clothing (Player)",
                    String::new(),
                    Action::Clothing(false),
                    true,
                ));
                rows.push(row(
                    "NPC Inspector",
                    String::new(),
                    Action::AppearancePage(Page::Inspector),
                    true,
                ));
                for a in [
                    crate::appearance::Archive::Npcs,
                    crate::appearance::Archive::Outfits,
                ] {
                    rows.push(row(
                        a.title(),
                        String::new(),
                        Action::AppearancePage(Page::Archive(a)),
                        true,
                    ));
                }
                rows.push(row(
                    "Character Looks (Player)",
                    String::new(),
                    Action::LookModel(0),
                    true,
                ));
                rows.push(row(
                    "Character Looks (Selected Model)",
                    String::new(),
                    Action::LookModel(1),
                    true,
                ));
                rows.push(row(
                    "Character Looks (NPC Inspector)",
                    String::new(),
                    Action::LookModel(2),
                    true,
                ));
                rows.push(row(
                    "Saved Character Looks",
                    String::new(),
                    Action::AppearancePage(Page::Stars),
                    true,
                ));
            }
            Page::Archive(a) => {
                rows.push(row(
                    "Save Current Appearance...",
                    String::new(),
                    Action::Capture(a, None, 0),
                    false,
                ));
                rows.push(row(
                    "Save Person You're Facing",
                    String::new(),
                    Action::Capture(a, None, 1),
                    false,
                ));
                rows.push(row(
                    "Save NPC Inspector's Ped",
                    String::new(),
                    Action::Capture(a, None, 2),
                    false,
                ));
                rows.push(row(
                    "Add More Slots",
                    String::new(),
                    Action::AppearanceMore(a),
                    false,
                ));
                for (i, l) in crate::appearance::list(a).iter().enumerate() {
                    let label = l
                        .as_ref()
                        .map_or_else(|| tr("Empty").into(), crate::appearance::label);
                    rows.push(Row {
                        label: format!("{}: {label}", i + 1),
                        value: l.as_ref().map_or(String::new(), |l| {
                            format!("{} {}", l.pieces.len(), tr("pieces"))
                        }),
                        help: String::new(),
                        link: true,
                        action: Action::AppearancePage(Page::AppearanceSlot(a, i)),
                    });
                }
            }
            Page::AppearanceSlot(a, i) => {
                for (label, mode) in [
                    ("Spawn", 0),
                    ("Become Them", 1),
                    ("Wear Outfit", 2),
                    ("Dress Selected Ped", 3),
                ] {
                    rows.push(row(
                        label,
                        String::new(),
                        Action::AppearanceApply(a, i, mode),
                        false,
                    ));
                }
                rows.push(row(
                    "Overwrite with Current Appearance",
                    String::new(),
                    Action::Capture(a, Some(i), 0),
                    false,
                ));
                rows.push(row(
                    "Overwrite with Nearest NPC",
                    String::new(),
                    Action::Capture(a, Some(i), 1),
                    false,
                ));
                rows.push(row(
                    "Rename...",
                    String::new(),
                    Action::AppearanceRename(a, i),
                    false,
                ));
                rows.push(row(
                    "Delete",
                    String::new(),
                    Action::AppearanceDelete(a, i),
                    false,
                ));
            }
            Page::LookModels(model) => {
                // One row per character, then that character's looks: this page is as long as "Playable characters" is
                // once the animals are taken out, which is what it was asked to be. The model the page was opened from
                // is the first row, so "this character's looks" is still one key press away.
                rows.push(row(
                    &format!("{} ({})", tr("This Model"), crate::people::name_of_key(model)),
                    String::new(),
                    Action::LooksOf(model),
                    true,
                ));
                for (key, name, category) in crate::people::characters() {
                    rows.push(row(name, tr(category).into(), Action::LooksOf(*key), true));
                }
            }
            Page::Looks(model) => {
                for i in 0..LOOK_COUNTS
                    .lock()
                    .unwrap()
                    .get(&model)
                    .copied()
                    .unwrap_or(0)
                {
                    rows.push(Row {
                        label: format!("{} {i}", tr("Look")),
                        value: if crate::appearance::stars().contains(&(model, i)) {
                            "★".into()
                        } else {
                            String::new()
                        },
                        help: tr("Right: star or unstar this look; Enter: open").into(),
                        link: true,
                        action: Action::AppearancePage(Page::Look(model, i)),
                    });
                }
            }
            Page::Look(model, i) => {
                for (label, mode) in [
                    ("Spawn", 0),
                    ("Become Them", 1),
                    ("Wear Their Look", 2),
                    ("Dress Selected Ped", 3),
                ] {
                    rows.push(row(
                        label,
                        String::new(),
                        Action::LookApply(model, i, mode),
                        false,
                    ));
                }
                rows.push(row(
                    "Star / Unstar",
                    String::new(),
                    Action::Star(model, i),
                    false,
                ));
            }
            Page::Stars => {
                for (model, i) in crate::appearance::stars() {
                    let name = crate::appearance::label(&crate::appearance::Look {
                        model,
                        ..Default::default()
                    });
                    rows.push(Row {
                        label: format!("{name} — {} {i}", tr("Look")),
                        value: String::new(),
                        help: String::new(),
                        link: true,
                        action: Action::AppearancePage(Page::Look(model, i)),
                    });
                }
            }
            Page::Failsafe => {
                info_row(&mut rows, "Now", "Whether the character you play has a head and a body right now.", crate::failsafe::health_text());
                let names = [("Restore Jason", "Jason back to his latest restore point: his own body, his wardrobe and every piece he wore, 1:1. The head and body come back even when the save's record has lost them (by their keys, else his own look). Works when he's invisible and nothing else restores him. Switches you to Jason first.", "Restore Jason (First Good Point)", "The same, from the first good look ever kept for Jason: later sessions never replace it, so it's there when a session starts on a damaged save."), ("Restore Lucia", "Lucia back to her latest restore point: her own body, her wardrobe and every piece she wore, 1:1. The head and body come back even when the save's record has lost them (by their keys, else her own look). Works when she's invisible and nothing else restores her. Switches you to Lucia first.", "Restore Lucia (First Good Point)", "The same, from the first good look ever kept for Lucia: later sessions never replace it, so it's there when a session starts on a damaged save.")];
                for (w, (name, help, gold_name, gold_help)) in names.into_iter().enumerate() {
                    let mut r = row(name, crate::failsafe::point_text(w, false), Action::Failsafe(w as u8), false);
                    r.help = tr(help).into();
                    rows.push(r);
                    let mut g = row(gold_name, crate::failsafe::point_text(w, true), Action::Failsafe(2 + w as u8), false);
                    g.help = tr(gold_help).into();
                    rows.push(g);
                }
                let mut both = row("Restore Both Characters", String::new(), Action::Failsafe(4), false);
                both.help = tr("Jason and Lucia each back to their latest restore point, one after the other, ending on the one you play now (the game's character swap in between).").into();
                rows.push(both);
                let mut save = row("Save Current As Restore Point", String::new(), Action::Failsafe(5), false);
                save.help = tr("Keep what the character you play wears now as their restore point and as their first good point. Only a whole look is kept: with a head and a body, and not in a character's look.").into();
                rows.push(save);
                info_row(&mut rows, "Good to Know", "Kerosene keeps a restore point for Jason and Lucia by itself: when a session starts and right before the first change you make, only when their head and body are there (Kerosene\restore_point.ini). After a restore, save the game: the game keeps the look in your save, and a damaged one comes back with every load until you do.", String::new());
            }
            Page::Reset => {
                let mut everything = row("Reset Everything", String::new(), Action::Reset(0), false);
                everything.help = tr("Every Kerosene setting back to its default and Jason and Lucia back as they were before Kerosene (their first good restore point). Your old settings go to Kerosene\\backup first; saved outfits, NPCs, vehicles and places stay. Press twice.").into();
                rows.push(everything);
                let mut settings = row("Reset Settings to Defaults", String::new(), Action::Reset(1), false);
                settings.help = tr("Every option, Remembered Options, hotkeys, Key Bindings, the menu's look and language, the Training Levels locks and Body Shape back to how Kerosene comes. Effects are switched off, your old settings are moved to Kerosene\\backup, and Kerosene reloads. Press twice.").into();
                rows.push(settings);
                let mut chars = row("Reset Characters to Original", String::new(), Action::Reset(2), false);
                chars.help = tr("Jason and Lucia back as they were before Kerosene: out of any model or look, Stay Undressed, Body Shape and the training locks off, and each put back from their first good restore point (Restore Character (Failsafe)). Your settings stay. Press twice.").into();
                rows.push(chars);
                let mut stays = row("What Stays", crate::reset::last_backup(), Action::Info, false);
                stays.help = tr("Saved outfits, Saved NPCs, saved vehicles, places, loadouts, Saved Character Looks, Spawn by Hash's Recent and the restore points are yours and stay. The game's own progress (cash, training levels, the story) is never set back. Asked for in issue #101.").into();
                rows.push(stays);
            }
            Page::Bookmarks => {
                rows.push(row(
                    "Undo Last Teleport",
                    crate::bookmarks::undo_count().to_string(),
                    Action::UndoTravel,
                    false,
                ));
                rows.push(row(
                    "Save Current Location...",
                    String::new(),
                    Action::SavePlace(false),
                    false,
                ));
                rows.push(row(
                    "Save Camera Location...",
                    String::new(),
                    Action::SavePlace(true),
                    false,
                ));
                rows.push(row(
                    "Go to Coordinates...",
                    String::new(),
                    Action::Coordinates,
                    false,
                ));
                for (i, m) in crate::bookmarks::list().into_iter().enumerate() {
                    let mut r = row(
                        "Bookmark",
                        format!("{:.1}  {:.1}  {:.1}", m.p[0], m.p[1], m.p[2]),
                        Action::Bookmark(i),
                        true,
                    );
                    r.label = m.name;
                    rows.push(r);
                }
            }
            Page::Bookmark(i) => {
                rows.push(row("Teleport", String::new(), Action::Travel(i), false));
                rows.push(row(
                    "Rename...",
                    String::new(),
                    Action::RenamePlace(i),
                    false,
                ));
                rows.push(row(
                    "Overwrite with Current Location",
                    String::new(),
                    Action::ReplacePlace(i),
                    false,
                ));
                rows.push(row("Delete", String::new(), Action::DeletePlace(i), false));
            }
            Page::Body(page) => {
                rows.extend(crate::bodyshape::rows(page).into_iter().map(|r| Row {
                    label: tr(r.label).into(),
                    value: r.value,
                    help: tr(r.help).into(),
                    link: r.page.is_some(),
                    action: if let Some(p) = r.page {
                        Action::BodyPage(p)
                    } else if let Some(e) = r.edit {
                        Action::Body(e)
                    } else {
                        Action::Info
                    },
                }));
            }
            Page::Weather | Page::WeatherGroup(_) => {
                use crate::weather::{self, Edit};
                let s = weather::snapshot();
                let group = match self.page {
                    Page::WeatherGroup(g) => g,
                    _ => 0,
                };
                if matches!(self.page, Page::Weather) {
                    let mut current = weather::name(s.next);
                    if s.prev != s.next {
                        current = format!("{} -> {current}", weather::name(s.prev));
                    }
                    rows.push(row("Current Weather", current, Action::Info, false));
                    rows.push(row(
                        "Keep This Weather",
                        tr(if s.keep { "on" } else { "off" }).into(),
                        Action::Weather(Edit::Keep),
                        false,
                    ));
                    rows.push(row(
                        "Rain",
                        tr(weather::RAIN[s.rain]).into(),
                        Action::Weather(Edit::Rain(1)),
                        false,
                    ));
                    rows.push(row(
                        "Wind",
                        tr(weather::WINDS[s.wind]).into(),
                        Action::Weather(Edit::Wind(1)),
                        false,
                    ));
                    rows.push(row(
                        "Snow",
                        tr(weather::SNOW[s.snow]).into(),
                        Action::Weather(Edit::Snow(1)),
                        false,
                    ));
                    rows.push(row(
                        "Snow Day",
                        String::new(),
                        Action::Weather(Edit::SnowDay),
                        false,
                    ));
                    rows.push(row(
                        "Lightning Strike",
                        String::new(),
                        Action::Weather(Edit::Lightning),
                        false,
                    ));
                    rows.push(row(
                        "Back to Normal Weather",
                        String::new(),
                        Action::Weather(Edit::Reset),
                        false,
                    ));
                    for i in 1..weather::GROUPS.len() {
                        rows.push(row(
                            weather::GROUPS[i],
                            String::new(),
                            Action::WeatherGroup(i),
                            true,
                        ));
                    }
                }
                for (i, t) in weather::types()
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.group == group)
                {
                    let mut r = row(
                        t.label,
                        if s.current == Some(i) {
                            tr("on").into()
                        } else {
                            String::new()
                        },
                        Action::Weather(Edit::Type(i)),
                        false,
                    );
                    r.help = t.id.into();
                    rows.push(r);
                }
            }
            Page::Loadouts => {
                let inventory = INVENTORY.lock().unwrap();
                for (k, name) in ["Long Guns", "Handguns", "Melee", "Throwable"]
                    .into_iter()
                    .enumerate()
                {
                    let hashes: Vec<_> = inventory
                        .iter()
                        .copied()
                        .filter(|h| weapons::carry_kind(*h) == k)
                        .collect();
                    rows.push(row(
                        name,
                        if hashes.is_empty() {
                            tr("none").into()
                        } else {
                            describe(&hashes)
                        },
                        Action::Info,
                        false,
                    ));
                }
                rows.push(row("Build a Loadout", String::new(), Action::Builder, true));
                rows.push(row(
                    "Save What I Carry...",
                    String::new(),
                    Action::Current,
                    false,
                ));
                for l in weapons::presets() {
                    rows.push(Row {
                        label: weapons::display_loadout_name(&l.name),
                        value: tr("Preset").into(),
                        help: describe(&l.weapons),
                        link: false,
                        action: Action::Apply(l, false),
                    });
                }
                for (i, l) in weapons::saved_loadouts().into_iter().enumerate() {
                    rows.push(Row {
                        label: l.name,
                        value: tr("Yours").into(),
                        help: describe(&l.weapons),
                        link: true,
                        action: Action::Saved(i),
                    });
                }
            }
            Page::Builder => {
                for (i, name) in SLOT_NAMES.iter().enumerate() {
                    rows.push(row(
                        name,
                        if self.slots[i] == 0 {
                            tr("Keep").into()
                        } else {
                            weapons::weapon_name(self.slots[i])
                        },
                        Action::Slot(i),
                        false,
                    ));
                }
                rows.push(row(
                    "Equip This Loadout",
                    String::new(),
                    Action::Apply(self.loadout(), true),
                    false,
                ));
                if self.editing.is_some() {
                    rows.push(row(
                        "Save Changes",
                        String::new(),
                        Action::SaveChanges,
                        false,
                    ));
                }
                rows.push(row(
                    "Save As Loadout...",
                    String::new(),
                    Action::SaveBuilder,
                    false,
                ));
                rows.push(row(
                    "Start From What I Carry",
                    String::new(),
                    Action::FromCurrent,
                    false,
                ));
                rows.push(row("Clear Choices", String::new(), Action::Clear, false));
            }
            Page::Saved(i) => {
                if let Some(l) = weapons::saved_loadouts().get(i).cloned() {
                    rows.push(row(
                        "Equip",
                        String::new(),
                        Action::Apply(l.clone(), false),
                        false,
                    ));
                    rows.push(row("Edit in Builder", String::new(), Action::Edit, true));
                    rows.push(row(
                        "Overwrite With What I Carry",
                        String::new(),
                        Action::Overwrite,
                        false,
                    ));
                    rows.push(row("Rename...", String::new(), Action::Rename, false));
                    rows.push(row("Delete", String::new(), Action::Delete, false));
                    rows.push(row("Weapons", describe(&l.weapons), Action::Info, false));
                }
            }
            Page::Progress => {
                let state = crate::progress::snapshot();
                for who in 0..2 {
                    let name = tr(["Jason", "Lucia"][who]);
                    let c = state.characters[who];
                    let mut r = row(
                        "Now",
                        format!("{} ({:.0})", tr(crate::progress::NAMES[c.profile]), c.score),
                        Action::Info,
                        false,
                    );
                    r.label = format!("{name}: {}", r.label);
                    rows.push(r);
                    for (label, value, action) in [
                        (
                            "Profile",
                            tr(crate::progress::NAMES[self.profiles[who]]).into(),
                            Action::Profile(who),
                        ),
                        (
                            "Score",
                            format!("{:.0}", self.scores[who]),
                            Action::Score(who),
                        ),
                        (
                            "Lock Profile",
                            tr(if c.locked { "on" } else { "off" }).into(),
                            Action::ProfileLock(who),
                        ),
                    ] {
                        let mut r = row(label, value, action, false);
                        r.label = format!("{name}: {}", r.label);
                        rows.push(r);
                    }
                }
                let status = state.bounds.map_or_else(
                    || format!("{:.0}", state.relationship),
                    |(lo, hi)| {
                        larp_core::i18n::format(
                            "trainer.progress.relation_status",
                            &[&state.relationship.round(), &lo, &hi],
                        )
                    },
                );
                rows.push(row("Now", status, Action::Info, false));
                rows.push(row(
                    "Relationship",
                    self.relation.to_string(),
                    Action::Relation,
                    false,
                ));
                rows.push(row(
                    "Set Relationship",
                    String::new(),
                    Action::SetRelation,
                    false,
                ));
                rows.push(row(
                    "Lock Relationship",
                    tr(if state.relation_locked { "on" } else { "off" }).into(),
                    Action::RelationLock,
                    false,
                ));
            }
            Page::Training => {
                for who in 0..2 {
                    let mut r = row(
                        crate::training::NAMES[who],
                        crate::training::levels(who),
                        Action::TrainingLead(who),
                        true,
                    );
                    r.help = tr(
                        "Set this character's strength, cardio and focus, or hold the values they have now.",
                    )
                    .into();
                    rows.push(r);
                }
            }
            Page::TrainingLead(who) => {
                use crate::training::{FOCUS, STRENGTH};
                let state = crate::training::snapshot();
                let values = crate::training::current(who);
                let level_labels = ["Strength Level", "Cardio Level", "Focus Level"];
                let point_labels = ["Strength Points", "Cardio Points", "Focus Points"];
                let lock_labels = [
                    "Lock Current Strength",
                    "Lock Current Cardio",
                    "Lock Current Focus",
                ];
                if let Some(values) = values.filter(|_| state.located & (1 << who) != 0) {
                    for skill in 0..3 {
                        let st = state.settings[who][skill];
                        let mut r = row(
                            level_labels[skill],
                            st.level.to_string(),
                            Action::TrainingLevel(who, skill),
                            false,
                        );
                        r.help = tr(
                            "Set the training level. Changing level starts its workout progress at zero.",
                        )
                        .into();
                        rows.push(r);
                        if skill != FOCUS {
                            let mut r = row(
                                if skill == STRENGTH {
                                    "Strength Workouts"
                                } else {
                                    "Cardio Workouts"
                                },
                                st.sessions.to_string(),
                                Action::TrainingSessions(who, skill),
                                false,
                            );
                            r.help = tr(
                                "Completed workouts within this level. Adjust these without changing level.",
                            )
                            .into();
                            rows.push(r);
                        }
                        let mut r = row(
                            point_labels[skill],
                            values[skill].points.to_string(),
                            Action::TrainingPoints(who, skill),
                            false,
                        );
                        r.help = tr(
                            "Points earned in this level. Enter a whole number. The game decides when you level up.",
                        )
                        .into();
                        rows.push(r);
                        let mut r = row(
                            lock_labels[skill],
                            tr(if st.locked { "on" } else { "off" }).into(),
                            Action::TrainingLock(who, skill),
                            false,
                        );
                        r.help = tr(
                            "Keep the current level and progress between sessions. Changing a value here also changes what is held.",
                        )
                        .into();
                        rows.push(r);
                    }
                    let mut r = row(
                        "Max Out Training",
                        String::new(),
                        Action::TrainingMaxOut(who),
                        false,
                    );
                    r.help = tr(
                        "Strength, cardio and focus at level 4, the highest the workouts give, with their progress at zero. Max health and stamina go up with them.",
                    )
                    .into();
                    rows.push(r);
                } else {
                    let mut r = row(
                        "Training data is not ready.",
                        String::new(),
                        Action::Info,
                        false,
                    );
                    r.help = tr(if !crate::training::supported() {
                        "Training levels require GTA VI game build 1.0.2.1."
                    } else {
                        "Training controls appear when the game loads this character's data."
                    })
                    .into();
                    rows.push(r);
                    // A stored lock must always be possible to turn off, including on an unsupported build.
                    for skill in 0..3 {
                        if state.settings[who][skill].locked {
                            let mut r = row(
                                lock_labels[skill],
                                tr("on").into(),
                                Action::TrainingLock(who, skill),
                                false,
                            );
                            r.help = tr("Turn off this saved lock.").into();
                            rows.push(r);
                        }
                    }
                }
                // Health & Fitness rows, whatever the record says.
                let readout = state.readouts[who];
                let f = readout.fitness;
                let number = |v: i32| {
                    if v >= 0 {
                        v.to_string()
                    } else {
                        "-".to_string()
                    }
                };
                let mut r = row("Max Health", number(f.max_health), Action::Info, false);
                r.help = tr(
                    "The character's maximum health. Each strength level adds 10, as the game's own workouts do.",
                )
                .into();
                rows.push(r);
                let mut r = row("Max Stamina", number(f.max_stamina), Action::Info, false);
                r.help = tr(
                    "The character's maximum stamina. Each cardio level adds 10, as the game's own workouts do.",
                )
                .into();
                rows.push(r);
                let mut r = row(
                    "Muscle / Weight",
                    format!("{} / {}", number(f.muscle), number(f.weight)),
                    Action::Info,
                    false,
                );
                r.help = tr(
                    "The body the game shows for this character's strength and weight (0 to 100).",
                )
                .into();
                rows.push(r);
                if state.playing == who as i32 {
                    let value = if readout.health >= 0 && readout.max_health > 0 {
                        format!("{} / {}", readout.health, readout.max_health)
                    } else {
                        "-".to_string()
                    };
                    let mut r = row("Health", value, Action::Info, false);
                    r.help = tr("Your health right now, and the most it can be.").into();
                    rows.push(r);
                }
                let mut r = row(
                    "Updating body appearance",
                    String::new(),
                    Action::Info,
                    false,
                );
                r.help = tr(
                    "After changing strength, save once and reload that same save to refresh the visible body.",
                )
                .into();
                rows.push(r);
            }
            Page::HashSpawn => {
                use crate::hashspawn as hs;
                let text = hs::text();
                let mut r = row(
                    "Hash or Name",
                    if text.is_empty() {
                        tr("(type or paste)").into()
                    } else {
                        text.clone()
                    },
                    Action::HashText,
                    false,
                );
                r.help = tr(
                    "A hash (0x8AB4E6C3, or a 16-digit model key), a decimal hash, or a name (banshee, a_c_shark, aviator). Ctrl+V pastes.",
                )
                .into();
                rows.push(r);
                let mut r = row(
                    "Type",
                    tr(hs::NAMES[hs::kind() as usize]).into(),
                    Action::HashKind,
                    false,
                );
                r.help = tr(
                    "Auto asks the game what it is. Pick one to say what you mean (a clothing piece Kerosene doesn't list, a vehicle preset).",
                )
                .into();
                rows.push(r);
                let mut r = row("Found", hs::found_text(), Action::Info, false);
                r.help = hs::found_desc();
                rows.push(r);
                match hs::found_kind() {
                    hs::VEH => {
                        let mut r = row("Spawn Vehicle", String::new(), Action::HashSpawnVehicle, false);
                        r.help = tr(
                            "As the Vehicle Spawner spawns: its rules (Despawn Previous, Spawn Inside, No Trackers) apply.",
                        )
                        .into();
                        rows.push(r);
                    }
                    hs::PED => {
                        let mut r = row("Spawn Ped", String::new(), Action::HashSpawnPed, false);
                        r.help = tr(
                            "In front of you, facing you, as the Ped Spawner does. The NPC Inspector selects it.",
                        )
                        .into();
                        rows.push(r);
                        let mut r = row("Become", String::new(), Action::HashBecome, false);
                        r.help = tr(
                            "As Model Changer does: Wear Their Look (you stay Jason or Lucia in their look) or Become Them, whichever Model Changer is set to. Restore Original Character brings you back.",
                        )
                        .into();
                        rows.push(r);
                    }
                    hs::OBJ => {
                        let mut r = row("Spawn Object", String::new(), Action::HashSpawnObject, false);
                        r.help = tr(
                            "On the ground in front of you, past its own size. It stays until you delete it here.",
                        )
                        .into();
                        rows.push(r);
                    }
                    hs::CLOTH => {
                        let mut r = row("Wear It", String::new(), Action::HashWear, false);
                        r.help = tr(
                            "On you: Jason or Lucia through their wardrobe (it stays), anyone else on their look.",
                        )
                        .into();
                        rows.push(r);
                        let mut r = row("Take It Off", String::new(), Action::HashTakeOff, false);
                        r.help = tr("Off you.").into();
                        rows.push(r);
                        let mut r = row(
                            "Put It on Selected NPC",
                            hs::selected_label(),
                            Action::HashWearSelected,
                            false,
                        );
                        r.help = tr(
                            "On the ped the NPC Inspector has selected (a ped you spawned is selected).",
                        )
                        .into();
                        rows.push(r);
                    }
                    hs::PART => {
                        let mut r = row(
                            "Fit to Your Vehicle",
                            hs::car_label(),
                            Action::HashFitPart,
                            false,
                        );
                        r.help = tr(
                            "In its slot, with the Mod Shop's fit: a part made for another model goes on too (it may not show on this one). Back to Stock is in the Mod Shop.",
                        )
                        .into();
                        rows.push(r);
                    }
                    hs::WEAP => {
                        let mut r = row("Give Weapon", String::new(), Action::HashGiveWeapon, false);
                        r.help = tr(
                            "Into your hands with full ammo, as the Weapons page gives: if that kind is full, it replaces one; nothing is dropped.",
                        )
                        .into();
                        rows.push(r);
                    }
                    hs::PRESET => {
                        let mut r = row(
                            "Apply to Your Vehicle",
                            hs::car_label(),
                            Action::HashApplyPreset,
                            false,
                        );
                        r.help = tr(
                            "The game's preset (a police, taxi or livery kit and its parts) on the car you're in.",
                        )
                        .into();
                        rows.push(r);
                    }
                    _ => {}
                }
                let results = hs::results_len();
                if results > 0 {
                    let mut r = row(
                        "Search Results",
                        results.to_string(),
                        Action::HashOpenResults,
                        true,
                    );
                    r.help = tr("Everything by that name: pick one to load it.").into();
                    rows.push(r);
                }
                let recent = hs::recent_len();
                let mut r = row(
                    "Recent",
                    if recent == 0 {
                        String::new()
                    } else {
                        recent.to_string()
                    },
                    Action::HashOpenRecent,
                    true,
                );
                r.help = tr("The last ones you used (kept between sessions): pick one to load it.").into();
                rows.push(r);
                let live = hs::live_objects();
                if hs::found_kind() == hs::OBJ || live > 0 {
                    let mut r = row(
                        "Freeze Objects",
                        tr(if hs::freeze() { "on" } else { "off" }).into(),
                        Action::HashFreeze,
                        false,
                    );
                    r.help = tr(
                        "Objects spawned from now on stay where they land (off: they fall, roll and can be pushed).",
                    )
                    .into();
                    rows.push(r);
                    let mut r = row("Delete Last Object", String::new(), Action::HashDeleteLast, false);
                    r.help = tr("The last object spawned here.").into();
                    rows.push(r);
                    let mut r = row(
                        "Delete All Objects",
                        if live > 0 {
                            live.to_string()
                        } else {
                            String::new()
                        },
                        Action::HashDeleteAll,
                        false,
                    );
                    r.help = tr("Every object spawned here that's still in the world.").into();
                    rows.push(r);
                }
                if !text.is_empty() {
                    let mut r = row("Clear", String::new(), Action::HashClear, false);
                    r.help = tr("Empty the box.").into();
                    rows.push(r);
                }
            }
            Page::HashResults => {
                use crate::hashspawn as hs;
                let results = hs::results();
                if results.is_empty() {
                    let mut r = row("No results", String::new(), Action::Info, false);
                    r.help = tr("Type a name on Spawn by Hash.").into();
                    rows.push(r);
                } else {
                    for (i, item) in results.iter().enumerate() {
                        let mut r = row(
                            &item.label,
                            tr(hs::SHORT[item.kind as usize]).into(),
                            Action::HashLoadResult(i),
                            false,
                        );
                        r.help = hs::item_help(item);
                        rows.push(r);
                    }
                }
            }
            Page::HashRecent => {
                use crate::hashspawn as hs;
                let recent = hs::recent();
                if recent.is_empty() {
                    let mut r = row("Nothing yet", String::new(), Action::Info, false);
                    r.help = tr("What you spawn, wear, fit or give from Spawn by Hash shows here.").into();
                    rows.push(r);
                } else {
                    for (i, item) in recent.iter().enumerate() {
                        let mut r = row(
                            &item.label,
                            tr(hs::SHORT[item.kind as usize]).into(),
                            Action::HashLoadRecent(i),
                            false,
                        );
                        r.help = hs::item_help(item);
                        rows.push(r);
                    }
                    let mut r = row("Clear Recent", String::new(), Action::HashClearRecent, false);
                    r.help = tr("Forget them all.").into();
                    rows.push(r);
                }
            }
        }
        self.title = self.page_title();
        self.rows = std::sync::Arc::new(rows);
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
    }
}
pub fn open(progress: bool, g: Game) -> Job {
    show(if progress {
        Page::Progress
    } else {
        Page::Loadouts
    });
    Box::new(move || {
        if progress {
            crate::progress::read_now(&g);
            let state = crate::progress::snapshot();
            if let Some(p) = PANEL.lock().unwrap().as_mut() {
                p.profiles = state.characters.map(|c| c.profile);
                p.scores = state.characters.map(|c| c.score);
                p.relation = state.relationship.round() as i32;
            }
        } else if let Some(l) = weapons::current_loadout(&g, String::new()) {
            *INVENTORY.lock().unwrap() = l.weapons;
        }
        refresh();
        String::new()
    })
}
fn show(page: Page) {
    let state = crate::progress::snapshot();
    *PANEL.lock().unwrap() = Some(Panel {
        title: String::new(),
        page,
        stack: Vec::new(),
        selected: 0,
        rows: std::sync::Arc::new(Vec::new()),
        slots: [0; 6],
        editing: None,
        text: None,
        profiles: state.characters.map(|c| c.profile),
        scores: state.characters.map(|c| c.score),
        relation: state.relationship.round() as i32,
        delete: None,
        shop_gen: crate::vehicle_shop::generation(),
    });
    training_page(page);
    refresh();
}
/// Keeps the training monitor's page in step with the panel: it scans only while a Training page is open.
fn training_page(page: Page) {
    match page {
        Page::Training => crate::training::open_root(),
        Page::TrainingLead(who) => crate::training::open_lead(who),
        _ => crate::training::leave(),
    }
}
pub fn open_training(_g: Game) -> Job {
    show(Page::Training);
    Box::new(String::new)
}
pub fn open_hash(g: Game) -> Job {
    show(Page::HashSpawn);
    Box::new(move || {
        crate::hashspawn::prime(&g);
        refresh();
        String::new()
    })
}
/// Opens Spawn by Hash from the Clothing page with its Type set to Clothing & Accessory.
pub fn open_hash_clothing(g: Game) -> Job {
    show(Page::HashSpawn);
    Box::new(move || {
        crate::hashspawn::prime(&g);
        crate::hashspawn::preset_kind(&g, crate::hashspawn::CLOTH);
        refresh();
        String::new()
    })
}
pub fn open_weather(_g: Game) -> Job {
    show(Page::Weather);
    Box::new(|| {
        crate::weather::refresh();
        refresh();
        String::new()
    })
}
pub fn open_vehicle_mods(_g:Game)->Job{show(Page::VehicleMods);Box::new(||{crate::vehicle_custom::load_paints();refresh();String::new()})}
/// Versions of a model: the one picked in the Spawner, or `None` for the vehicle you are in.
pub fn open_versions(_g:Game,model:Option<u64>)->Job{*VERSIONS.lock().unwrap()=model;show(Page::VehicleVersions);Box::new(||{refresh();String::new()})}
pub fn open_drive(_g:Game)->Job{show(Page::AutoDrive);Box::new(String::new)}
pub fn open_world(_g:Game)->Job {show(Page::World);Box::new(String::new)}
pub fn open_heat(_g:Game)->Job {show(Page::Heat);Box::new(String::new)}
pub fn open_abilities(_g:Game)->Job {show(Page::Abilities);Box::new(String::new)}
pub fn open_body(_g: Game) -> Job {
    crate::bodyshape::open();
    show(Page::Body(0));
    Box::new(|| String::new())
}
pub fn open_appearance(_g: Game) -> Job {
    show(Page::Appearance);
    Box::new(String::new)
}
pub fn open_failsafe(_g: Game) -> Job {
    show(Page::Failsafe);
    Box::new(String::new)
}
pub fn open_reset(_g: Game) -> Job {
    show(Page::Reset);
    Box::new(String::new)
}
pub fn open_bookmarks(_g: Game) -> Job {
    show(Page::Bookmarks);
    Box::new(String::new)
}
pub fn suspend() {
    crate::bodyshape::close();
    crate::training::leave();
    if let Some(p) = PANEL.lock().unwrap().as_mut() {
        p.text = None;
    }
}
pub fn active() -> bool {
    PANEL.lock().unwrap().is_some()
}
pub fn typing() -> bool {
    PANEL
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|p| p.text.is_some())
}
pub fn inspector_visible()->bool{crate::menu::is_open()&&PANEL.lock().unwrap().as_ref().is_some_and(|p|matches!(p.page,Page::Inspector|Page::Ped|Page::PedScenarios(_)))}
pub fn refresh() {
    // A caller that already holds the panel's lock (`key` does, for its whole body) must not take it again: a `Mutex`
    // is not reentrant, so the second `lock()` waits on itself and the thread — the one the game update runs on — never
    // comes back. Ask for the rebuild instead; the next look at the panel does it.
    if IN_PANEL.with(std::cell::Cell::get) {
        refresh_soon();
        return;
    }
    if let Some(p) = PANEL.lock().unwrap().as_mut() {
        p.rebuild();
    }
}

/// A rebuild for the next time the panel is looked at. The script thread's tick calls this rather than [`refresh`]: it
/// must not take the panel's lock, which the host's input poll holds while it builds a page, and the game update must
/// never wait for that (that wait is the twenty-second freeze).
static REBUILD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn refresh_soon() {
    REBUILD.store(true, std::sync::atomic::Ordering::Release);
}

thread_local! {
    /// Whether this thread is holding the panel's lock. Read by [`refresh`], which must never take it twice.
    static IN_PANEL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Marks the panel as held for as long as it lives: made right after `PANEL.lock()`, dropped with the guard.
struct PanelHeld;

impl PanelHeld {
    fn take() -> Self {
        IN_PANEL.with(|f| f.set(true));
        Self
    }
}

impl Drop for PanelHeld {
    fn drop(&mut self) {
        IN_PANEL.with(|f| f.set(false));
    }
}

/// The pages that show what the mod shop cached: those are rebuilt when its generation moves, so an answer the script
/// thread had to look up (a part's colour, a model's other parts) appears without another key press.
fn shop_page(page: Page) -> bool {
    matches!(
        page,
        Page::VehicleShop
            | Page::VehicleShopGroup(_)
            | Page::VehicleShopSlot(_)
            | Page::VehicleShopMore(_)
            | Page::VehicleShopEvery(_)
            | Page::VehicleWheels
            | Page::VehiclePaint
    )
}

/// Rebuilds a panel when it was asked to, or when the mod shop's caches moved under it.
fn rebuild_if_due(p: &mut Panel) {
    let shop_gen = crate::vehicle_shop::generation();
    let soon = REBUILD.swap(false, std::sync::atomic::Ordering::AcqRel);
    if soon || (p.shop_gen != shop_gen && shop_page(p.page)) {
        p.shop_gen = shop_gen;
        p.rebuild();
    }
}
pub fn view() -> Option<View> {
    let mut p = PANEL.lock().unwrap();
    let _held = PanelHeld::take();
    let p = p.as_mut()?;
    rebuild_if_due(p);
    if matches!(
        p.page,
        Page::Speedometer | Page::Director | Page::VehicleMods | Page::VehiclePaint | Page::AutoDrive | Page::Abilities | Page::Progress | Page::Weather | Page::WeatherGroup(_) | Page::Body(_) | Page::Failsafe | Page::Reset
    ) {
        p.rebuild();
    }
    let selected = p.rows.get(p.selected);
    let preview = match (p.page, selected.map(|r| &r.action)) {
        (Page::Looks(model), _) => Some(character_preview(model, tr("Character Looks"))),
        (Page::Look(model, index), _) => Some(character_preview(model, &format!("{} {index}", tr("Look")))),
        (Page::Stars, Some(Action::AppearancePage(Page::Look(model, index)))) => Some(character_preview(*model, &format!("{} {index}", tr("Look")))),
        (Page::Archive(archive), Some(Action::AppearancePage(Page::AppearanceSlot(_, index)))) => crate::appearance::list(archive).get(*index).and_then(Option::as_ref).map(|look| character_preview(look.model, &crate::appearance::label(look))),
        (Page::AppearanceSlot(archive, index), _) => crate::appearance::list(archive).get(index).and_then(Option::as_ref).map(|look| character_preview(look.model, &crate::appearance::label(look))),
        (Page::Catalog(_, _), Some(Action::Wear(_, item_index))) => {
            crate::wardrobe::items().get(*item_index).map(|item| crate::preview::Card {
                kind: crate::preview::Kind::Clothing,
                name: crate::wardrobe::label(item),
                key: format!("{:08x}", item.id),
                alts: Vec::new(),
                detail: format!("{} / {:08X}", tr(match item.gender { 1=>"Male",2=>"Female",_=>"Any" }), item.id),
                tint: None,
            })
        }
        (Page::Worn(_), Some(Action::TakeOff(_, id))) => Some(crate::preview::Card {
            kind: crate::preview::Kind::Clothing,
            name: crate::wardrobe::item_label(*id), key: format!("{id:08x}"), alts: Vec::new(),
            detail: format!("{} / {:08X}", tr("Currently Worn"), id), tint: None,
        }),
        (Page::Inspector, Some(Action::Ped(i))) => crate::inspector::list().get(*i).map(|ped| {
            let animal = crate::people::catalog_details(ped.model).is_some_and(|(category, _)| category.starts_with("Animals"));
            crate::preview::Card { kind: if animal { crate::preview::Kind::Animal } else { crate::preview::Kind::Ped },
                name: ped.name.clone(), key: crate::preview::slug(&ped.name), alts: Vec::new(), detail: format!("{} · {:.1} m", tr("NPC Inspector"), ped.distance), tint: None }
        }),
        (Page::VehicleVersions, _) => {
            let key=VERSIONS_SHOWN.load(std::sync::atomic::Ordering::Relaxed);
            let name=crate::car::model_key_name(key).map(crate::preview::slug).unwrap_or_default();
            (!name.is_empty()).then(|| crate::preview::Card::new(
                crate::preview::Kind::Vehicle,
                crate::car::vehicle_label(key).map_or_else(||format!("{key:016X}"),crate::lang::text),
                name,
                tr("Versions").to_owned(),
            ))
        }
        (Page::VehicleSaved(i), _) => crate::vehicle_archive::list().get(i).map(|v| crate::preview::Card {
            // Named by whoever captured it, pictured by its model: try the name, then the model's identifier.
            kind: crate::preview::Kind::Vehicle, name: v.name.clone(), key: crate::preview::slug(&v.name),
            alts: crate::car::model_key_name(v.model).map(|n| vec![crate::preview::slug(n)]).unwrap_or_default(),
            detail: format!("{} · {} {}", tr("Captured Vehicles"), v.items.len(), tr("Parts")), tint: None,
        }),
        (Page::VehiclePaint, _) => {
            let rgb=crate::vehicle_custom::paint_rgb();
            Some(crate::preview::Card { kind: crate::preview::Kind::Livery, name: tr("Paint Colour").into(),
                key: crate::preview::slug(&p.rows.get(p.selected).map_or_else(||"paint".into(),|r|r.label.clone())),
                alts: Vec::new(),
                detail: format!("RGB {}, {}, {}",rgb[0],rgb[1],rgb[2]),
                tint: Some((u32::from(rgb[0])<<16)|(u32::from(rgb[1])<<8)|u32::from(rgb[2])) })
        }
        (Page::Builder, Some(Action::Slot(i))) => {
            let hash=p.slots[*i];
            let name=if hash==0 { String::new() } else { weapons::weapon_name(hash) };
            (!name.is_empty()).then(|| crate::preview::Card { kind: crate::preview::Kind::Weapon, key:crate::preview::slug(&name),
                alts:vec![format!("{hash:08x}")], name, detail:tr("Loadout weapon slot").into(), tint:None })
        }
        (Page::Loadouts, Some(Action::Apply(loadout, _))) | (Page::Saved(_), Some(Action::Apply(loadout, _))) => Some(crate::preview::Card {
            kind: crate::preview::Kind::Equipment, name: loadout.name.clone(), key:crate::preview::slug(&loadout.name),
            alts: Vec::new(), detail: describe(&loadout.weapons), tint:None,
        }),
        (Page::Saved(i), _) => weapons::saved_loadouts().get(i).map(|l| crate::preview::Card {
            kind:crate::preview::Kind::Equipment,name:l.name.clone(),key:crate::preview::slug(&l.name),alts:Vec::new(),detail:describe(&l.weapons),tint:None,
        }),
        _ => None,
    };
    Some(View {
        title: p.title.clone(),
        rows: p.rows.clone(),
        selected: p.selected,
        prompt: p.text.as_ref().map(|(edit, s)| {
            format!(
                "{} {s}|",
                tr(match edit {
                    Edit::Appearance(..) | Edit::AppearanceRename(..) => "Name this appearance:",
                    Edit::Vehicle(..) => "Name this vehicle:",
                    Edit::Coordinates => "Coordinates X Y Z (or X Y):",
                    Edit::PaintRgb(_) => "Red Green Blue (0-255), or #RRGGBB:",
                    Edit::Place(..) | Edit::PlaceRename(_) => "Name this location:",
                    Edit::TrainingPoints(_, skill, _) => match skill {
                        0 => "Strength Points",
                        1 => "Cardio Points",
                        _ => "Focus Points",
                    },
                    Edit::HashText => "Hash or name (Ctrl+V pastes):",
                    _ => "Name this loadout:",
                })
            )
        }),
        preview,
    })
}

fn character_preview(model:u64, detail:&str)->crate::preview::Card {
    let name=crate::people::models().iter().find(|(hash,_)|*hash==model).map(|(_,name)|name.clone()).unwrap_or_else(||format!("{model:016X}"));
    let animal=crate::people::catalog_details(model).is_some_and(|(category,_)|category.starts_with("Animals"));
    crate::preview::Card{kind:if animal{crate::preview::Kind::Animal}else{crate::preview::Kind::Ped},key:crate::preview::slug(&name),alts:Vec::new(),name,detail:detail.into(),tint:None}
}
fn save(mut loadout: Loadout, name: String, index: Option<usize>) -> String {
    let mut saved = weapons::saved_loadouts();
    loadout.name = name
        .trim()
        .replace(['|', '\n', '\r'], " ")
        .chars()
        .take(64)
        .collect();
    if loadout.name.is_empty() {
        return tr("Cancel").into();
    }
    if loadout.weapons.is_empty() {
        return larp_core::i18n::text("trainer.weapon.loadout_no_weapons").into();
    }
    if let Some(i) = index {
        if i >= saved.len() {
            return tr("Trainer action failed").into();
        }
        saved[i] = loadout.clone();
    } else {
        if saved.len() >= 32 {
            return larp_core::i18n::text("trainer.weapon.loadout_full").into();
        }
        saved.push(loadout.clone());
    }
    if weapons::save_loadouts(&saved) {
        larp_core::i18n::format("trainer.weapon.loadout_saved", &[&loadout.name])
    } else {
        larp_core::i18n::text("trainer.weapon.loadout_save_failed").into()
    }
}
/// key: 1 up, 2 down, 3 left, 4 right, 5 enter, 6 back,
/// 7 character, 8 backspace, 9 escape, 11 paste. Heavy work returns to the menu worker.
pub fn key(g: Game, key: i32, text: &str) -> Option<Job> {
    let mut guard = PANEL.lock().unwrap();
    let _held = PanelHeld::take();
    let p = guard.as_mut()?;
    rebuild_if_due(p);
    if let Some((edit, mut value)) = p.text.take() {
        match key {
            7 => {
                if value.chars().count() < TEXT_MAX {
                    value.push_str(text);
                }
            }
            11 => {
                let room = TEXT_MAX.saturating_sub(value.chars().count());
                let mut chars = text.chars();
                let add: String = chars.by_ref().take(room).collect();
                value.push_str(&add);
                if chars.next().is_some() {
                    crate::menu::notify(crate::lang::format_text(
                        "Pasted text cut to %d characters",
                        &[&TEXT_MAX],
                    ));
                }
            }
            8 => {
                value.pop();
            }
            6 | 9 => {
                return None;
            }
            5 | 4 => {
                let built = p.loadout();
                return Some(Box::new(move || {
                    let result = match edit {
                        Edit::Vehicle(i,rename) => if rename{crate::vehicle_archive::rename(i.unwrap_or(usize::MAX),&value)}else{crate::vehicle_archive::save(&value,i)},
                        Edit::SavedName(i) => {let r=crate::vehicle_saved::save(i,&value);refresh();r}
                        Edit::DriveSearch => {*DRIVE_QUERY.lock().unwrap()=value.clone();String::new()},
                        Edit::PartSearch(_) => {*PART_QUERY.lock().unwrap()=value.trim().to_string();refresh();String::new()},
                        Edit::Appearance(a, i, source) => {
                            crate::appearance::store(g, a, i, source, &value)
                        }
                        Edit::AppearanceRename(a, i) => crate::appearance::rename(a, i, &value),
                        Edit::Place(index, camera) => {
                            crate::bookmarks::capture(&g, &value, index, camera)
                        }
                        Edit::PlaceRename(i) => crate::bookmarks::rename(i, &value),
                        Edit::Coordinates => crate::bookmarks::coordinates(&g, &value),
                        Edit::PaintRgb(secondary) => crate::vehicle_custom::set_rgb(secondary, &value),
                        Edit::Current => weapons::current_loadout(&g, value.clone()).map_or_else(
                            || tr("Trainer action failed").into(),
                            |l| save(l, value, None),
                        ),
                        Edit::Builder => save(built, value, None),
                        Edit::Rename(i) => weapons::saved_loadouts().get(i).cloned().map_or_else(
                            || tr("Trainer action failed").into(),
                            |l| save(l, value, Some(i)),
                        ),
                        Edit::TrainingPoints(who, skill, initial_level) => {
                            crate::training::set_points(who, skill, initial_level, &value)
                        }
                        Edit::HashText => {
                            crate::hashspawn::set_text(&g, &value);
                            String::new()
                        }
                    };
                    refresh();
                    result
                }));
            }
            _ => {}
        }
        p.text = Some((edit, value));
        return None;
    }
    let n = p.rows.len().max(1);
    // Code 10: absolute row selection from mouse hit-testing.
    if key == 10 {
        p.selected = if text.is_empty() {
            0
        } else {
            text.parse::<usize>().unwrap_or(0).min(n - 1)
        };
        return None;
    }
    if key == 1 {
        p.selected = (p.selected + n - 1) % n;
        return None;
    }
    if key == 2 {
        p.selected = (p.selected + 1) % n;
        return None;
    }
    if key == 6 || key == 9 || key == 8 {
        if let Some((page, sel)) = p.stack.pop() {
            p.page = page;
            p.selected = sel;
            training_page(page);
            p.rebuild();
        } else {
            crate::bodyshape::close();
            crate::training::leave();
            *guard = None;
        }
        return None;
    }
    if ![3, 4, 5].contains(&key) {
        return None;
    }
    if crate::bindings::picking() && key!=3 && (key==4||p.rows.get(p.selected).is_some_and(|r|!r.link)) && !matches!(p.page,Page::Bindings|Page::Binding(_)) {
        let english=crate::lang::english(||{p.rebuild();p.rows.get(p.selected).map(|r|r.label.clone())});
        if let Some(label)=english {if !matches!(p.rows[p.selected].action,Action::Info){let target=serde_json::json!({"feature":p.page,"row":label,"slots":p.slots,"editing":p.editing});let title=format!("{} > {}",crate::lang::english(||p.page_title()),label);crate::bindings::picked(target,title);p.page=Page::Bindings;p.stack.clear();p.rebuild();return None;}}p.rebuild();return None;
    }
    let action = p.rows.get(p.selected)?.action.clone();
    let step = if key == 3 { -1 } else { 1 };
    let is_enter = key == 5;
    let mut job: Option<Job> = None;
    match action {
        Action::Guard(i)=>{if key!=3||i<4{job=Some(Box::new(move||{let r=crate::bodyguards::action(g,i,step);refresh();r}));}}
        Action::Remember(i)=>{job=Some(Box::new(move||{let r=crate::remember::action(i);refresh();r}));}
        Action::BindingAdd => {if crate::bindings::start_pick(){*guard=None;}return None;}
        Action::BindingEdit(i) => {p.push(Page::Binding(i));}
        Action::BindingOption(i,a) => {if a==5 {job=Some(Box::new(move||crate::bindings::try_it(g,i)));}else{job=Some(Box::new(move||{let r=crate::bindings::change(i,a);refresh();r}));}}

        Action::Visual(i) => {job=Some(Box::new(move||{let r=crate::visuals::change(i,step);refresh();r}));}
        Action::Speedometer(i) => {job=Some(Box::new(move||{let r=crate::speedometer::action(i,step);refresh();r}));}
        Action::Director(i) => {job=Some(Box::new(move||{let r=crate::director::action(i,step);refresh();r}));}
        Action::WearLookOption(i) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = match i {
                        0 | 1 => crate::wearlook::toggle(i == 1),
                        2 => crate::wearlook::again(g),
                        _ => crate::wearlook::restore(g),
                    };
                    refresh();
                    r
                }));
            }
        }

        Action::VehicleCapture => {if key!=3{p.text=Some((Edit::Vehicle(None,false),String::new()));}}
        Action::VehicleSavedAction(i,a) => {if key!=3{match a{0=>job=Some(Box::new(move||crate::vehicle_archive::spawn(g,i))),1|2=>p.text=Some((Edit::Vehicle(Some(i),a==2),crate::vehicle_archive::list().get(i).map_or(String::new(),|r|r.name.clone()))),_=>{job=Some(Box::new(move||{let r=crate::vehicle_archive::delete(i);show(Page::VehiclesSaved);r}));}}}}
        Action::VehicleSavedSave => {if key!=3{p.text=Some((Edit::SavedName(usize::MAX),String::new()));}}
        Action::VehicleSavedMore => {if key!=3{job=Some(Box::new(move||{let r=crate::vehicle_saved::add_slots();refresh();r}));}}
        Action::VehicleSavedSlotAction(i,a) => {if key!=3{match a{
            0=>job=Some(Box::new(move||crate::vehicle_saved::spawn(&g,i))),
            1=>job=Some(Box::new(move||crate::vehicle_saved::apply_current(&g,i))),
            2=>p.text=Some((Edit::SavedName(i),crate::vehicle_saved::label(i))),
            3=>p.text=Some((Edit::SavedName(i),crate::vehicle_saved::label(i))),
            _=>{job=Some(Box::new(move||{let r=crate::vehicle_saved::delete(i);refresh();r}));}
        }}}
        Action::VehiclePreset(step) => {if key!=3{job=Some(Box::new(move||crate::vehmods::cycle_preset(step)));}}
        Action::VehicleShopGroup(i) => {p.push(Page::VehicleShopGroup(i));}
        Action::VehicleShopSlot(slot) => {p.push(Page::VehicleShopSlot(slot));}
        Action::VehicleShopFit(slot,item,any) => {if key!=3{job=Some(Box::new(move||{let r=crate::vehicle_shop::fit(slot,item,any);refresh();r}));}}
        Action::VehicleShopStock => {if key!=3{job=Some(Box::new(move||{let r=crate::vehicle_shop::back_to_stock();refresh();r}));}}
        Action::VehicleShopUpgrade => {if key!=3{job=Some(Box::new(move||{let r=crate::vehicle_shop::full_upgrade();refresh();r}));}}
        Action::VehicleShopRandom => {if key!=3{job=Some(Box::new(move||{let r=crate::vehicle_shop::random_look();refresh();r}));}}
        // These two rebuild the page in place (`p.rebuild()`), never through `refresh()`: this function already holds the
        // panel's lock in `guard`, and `refresh()` takes it again — a `Mutex` is not reentrant, so the input poll deadlocked
        // on itself inside the game update, the title stopped being fed, and twenty seconds later its watchdog ended the
        // run. That was the freeze on turning Show Every Slot (and Bulletproof Tires) on or off.
        Action::VehicleShopEverything => {if key!=3{crate::vehicle_shop::set_everything(!crate::vehicle_shop::everything());crate::settings::save();p.rebuild();}}
        Action::VehicleShopSearch(slot) => {if key!=3{p.text=Some((Edit::PartSearch(slot),PART_QUERY.lock().unwrap().clone()));}}
        Action::VehicleShopBulletproof => {if key!=3{crate::vehicle_shop::set_bulletproof(!crate::vehicle_shop::bulletproof());crate::settings::save();p.rebuild();}}
        Action::VehicleShopFixTyres => {if key!=3{job=Some(Box::new(move||{let r=crate::vehicle_shop::fix_tyres();refresh();r}));}}
        Action::VehicleSpawn(i) => {job=Some(Box::new(move||{let r=crate::vehicle_spawn::change(i,step);refresh();r}));}
        Action::VehicleDeleteCurrent => {if key!=3{job=Some(Box::new(move||{
            let Some(h)=crate::vehmods::vehicle() else{return tr("Get in a vehicle first").into()};
            let Some(v)=crate::vehmods::entity(h) else{return tr("Vehicle not found").into()};
            let name=crate::vehicle_shop::car_name();
            let ok=crate::spawn::delete_vehicle(&g,v);
            refresh();
            format!("{} {}",tr(if ok{"Deleted"}else{"Couldn't delete"}),if name.is_empty(){tr("the vehicle").to_string()}else{name})
        }));}}
        Action::VehicleDeleteLast => {if key!=3{job=Some(Box::new(move||{
            let v=crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);
            if v==0||!crate::spawn::is_live_vehicle(&g,v){return tr("Nothing to delete").into()}
            let ok=crate::spawn::delete_vehicle(&g,v);
            refresh();
            tr(if ok{"Vehicle deleted"}else{"Couldn't delete the vehicle"}).into()
        }));}}
        Action::VehicleDeleteAll => {if key!=3{job=Some(Box::new(move||{
            let n=crate::spawn::delete_spawned_vehicles(&g);
            refresh();
            format!("{} ({n})",tr("Vehicles deleted"))
        }));}}
        Action::VehicleVersion(hash,label,preset) => {if key!=3{job=Some(Box::new(move||{
            if preset==0 {crate::vehicle_spawn::spawn(&g,hash,&label)}
            else {crate::menu::spawn_unique(&g,&label,hash,4.,&label,preset,true)}
        }));}}
        Action::VehicleMod(paint,i) => {job=Some(Box::new(move||{let r=crate::vehicle_custom::action(paint,i,step);refresh();r}));}
        Action::PaintCatalog => {if key!=3{job=Some(Box::new(move||{
            // Reading the catalog is a long walk of the game's item definitions, so it is done here on the worker
            // and the page is pushed when it is there — the row that opens this used to answer with a count only.
            let count=crate::vehicle_custom::load_paints();
            if let Some(p)=PANEL.lock().unwrap().as_mut(){p.push(Page::PaintCatalog);p.rebuild();}
            if count{crate::vehicle_custom::paint_count().to_string()}else{tr("The game's paint catalog can't be read on this build").into()}
        }));}}
        Action::PaintItem(slot,hash) => {if key!=3{job=Some(Box::new(move||{let r=crate::vehicle_custom::apply_paint(slot,hash);refresh();r}));}}
        Action::VehiclePaintRgb(secondary) => {if key!=3{let rgb=crate::vehicle_custom::paint_rgb_at(secondary);p.text=Some((Edit::PaintRgb(secondary),format!("{} {} {}",rgb[0],rgb[1],rgb[2])));}}
        Action::Drive(i) => {if i>=4||key!=3{job=Some(Box::new(move||{let r=crate::autodrive::action(g,i,step);refresh();r}));}}
        Action::DriveSaved(i) => {if key!=3{job=Some(Box::new(move||crate::bookmarks::list().get(i).map_or_else(||tr("Trainer action failed").into(),|m|crate::autodrive::fixed(m.p,m.name.clone()))));}}
        Action::DrivePlace(i) => {if key!=3{job=Some(Box::new(move||crate::menu::landmark_rows().get(i).map_or_else(||tr("Trainer action failed").into(),|p|crate::autodrive::fixed([p.x,p.y,p.z],crate::lang::text(&p.name).into()))));}}
        Action::DriveSearch => {if key!=3{p.text=Some((Edit::DriveSearch,DRIVE_QUERY.lock().unwrap().clone()));}}
        Action::World(i) => {job=Some(Box::new(move||{let r=crate::world_controls::change(g,i,step);refresh();r}));}
        Action::Heat(i) => {job=Some(Box::new(move||{let r=crate::heat::action(g,i);refresh();r}));}
        Action::Ability(i) => {job=Some(Box::new(move||{let r=crate::abilities::change(g,i,step);refresh();r}));}
        Action::BodyControl(i) => {job=Some(Box::new(move||{let r=crate::swap::option(i);refresh();r}));}
        Action::WardrobeFilter => { crate::wardrobe::cycle_filter(key == 3); crate::wardrobe::want_gender(); }
        Action::InspectorOption(i)=>{job=Some(Box::new(move||{let r=crate::inspector::option(i,step);refresh();r}));}
        Action::InspectorCycle(dir)=>{job=Some(Box::new(move||{let r=crate::inspector::cycle(g,dir);if crate::appearance::selected(g).is_some(){if let Some(p)=PANEL.lock().unwrap().as_mut(){p.push(Page::Ped);p.rebuild();}}r}));}
        Action::InspectorAimed=>{job=Some(Box::new(move||{let r=crate::inspector::select_aimed(g);if crate::appearance::selected(g).is_some(){if let Some(p)=PANEL.lock().unwrap().as_mut(){p.push(Page::Ped);p.rebuild();}}r}));}
        Action::PedScenario(hash)=>{job=Some(Box::new(move||crate::scenarios::on_selected(g,hash)));}
        Action::Scan => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::inspector::scan(g);
                    refresh();
                    r
                }));
            }
        }
        Action::Ped(i) => {
            if key != 3 && crate::inspector::select(i) {
                p.push(Page::Ped);
            }
        }
        Action::PedAction(i) => {
            if key != 3 {
                job = Some(Box::new(move || crate::inspector::act(g, i)));
            }
        }
        Action::Clothing(npc) | Action::Worn(npc) => {
            if key != 3 {
                let worn = matches!(action, Action::Worn(_));
                job = Some(Box::new(move || {
                    crate::wardrobe::refresh(g, npc);
                    if let Some(p) = PANEL.lock().unwrap().as_mut() {
                        p.push(if worn {
                            Page::Worn(npc)
                        } else {
                            Page::Wardrobe(npc)
                        });
                        p.rebuild();
                    }
                    String::new()
                }));
            }
        }
        Action::ClothingAction(npc, i) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::wardrobe::action(g, npc, i);
                    refresh();
                    r
                }));
            }
        }
        Action::Wear(npc, i) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::wardrobe::wear(g, npc, i);
                    refresh();
                    r
                }));
            }
        }
        Action::TakeOff(npc, i) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::wardrobe::remove(g, npc, i);
                    refresh();
                    r
                }));
            }
        }

        Action::AppearancePage(page) => {
            if let Page::Look(model, i) = page
                && key == 4
                && matches!(p.page, Page::Looks(_))
            {
                job = Some(Box::new(move || crate::appearance::star(model, i)));
            } else if key != 3 {
                // The Spawner's link means "the vehicle you are in"; a Spawner row's Right picks a model instead.
                if matches!(page, Page::VehicleVersions) {
                    *VERSIONS.lock().unwrap() = None;
                }
                p.push(page);
            }
        }
        Action::Capture(a, i, source) => {
            if key != 3 {
                p.text = Some((Edit::Appearance(a, i, source), String::new()));
            }
        }
        Action::AppearanceRename(a, i) => {
            if key != 3 {
                let name = crate::appearance::list(a)
                    .get(i)
                    .and_then(|l| l.as_ref())
                    .map_or(String::new(), |l| l.name.clone());
                p.text = Some((Edit::AppearanceRename(a, i), name));
            }
        }
        Action::AppearanceApply(a, i, mode) => {
            if key != 3 {
                job = Some(Box::new(move || crate::appearance::apply(g, a, i, mode)));
            }
        }
        Action::AppearanceMore(a) => {
            if key != 3 {
                job = Some(Box::new(move || crate::appearance::add_slots(a)));
            }
        }
        Action::AppearanceDelete(a, i) => {
            if key != 3 {
                if p.delete.is_some_and(|t| t.elapsed().as_secs() < 3) {
                    p.page = Page::Archive(a);
                    p.stack.clear();
                    job = Some(Box::new(move || crate::appearance::delete(a, i)));
                } else {
                    p.delete = Some(std::time::Instant::now());
                    return Some(Box::new(|| tr("Press again to delete").into()));
                }
            }
        }
        Action::LookModel(source) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let model = match source {
                        0 => crate::appearance::player(g).map(|v| v.0),
                        2 => crate::appearance::selected(g).map(|v| v.0),
                        _ => Some(crate::people::chosen_model().0),
                    };
                    let Some(model) = model else {
                        return tr("That ped is gone").into();
                    };
                    // The characters first, that model's own looks at the top of them: the page used to open straight
                    // onto the one model's looks, which for a character with thirty of them looked like the trainer
                    // only knew thirty characters at all.
                    if let Some(p) = PANEL.lock().unwrap().as_mut() {
                        p.push(Page::LookModels(model));
                        p.rebuild();
                    }
                    String::new()
                }));
            }
        }
        Action::LooksOf(model) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    crate::metaped::prepare_model(g, model);
                    let count = crate::metaped::looks(g, model).len();
                    LOOK_COUNTS.lock().unwrap().insert(model, count);
                    if let Some(p) = PANEL.lock().unwrap().as_mut() {
                        p.push(Page::Looks(model));
                        p.rebuild();
                    }
                    if count == 0 {
                        tr("No looks of its own").into()
                    } else {
                        String::new()
                    }
                }));
            }
        }
        Action::LookApply(model, i, mode) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    crate::appearance::apply_look(g, model, i, mode)
                }));
            }
        }
        Action::Star(model, i) => {
            if key != 3 {
                job = Some(Box::new(move || crate::appearance::star(model, i)));
            }
        }

        Action::Bookmark(i) => {
            if key != 3 {
                p.push(Page::Bookmark(i));
            }
        }
        Action::SavePlace(camera) => {
            if key != 3 {
                p.text = Some((Edit::Place(None, camera), String::new()));
            }
        }
        Action::RenamePlace(i) => {
            if key != 3 {
                p.text = Some((
                    Edit::PlaceRename(i),
                    crate::bookmarks::list()
                        .get(i)
                        .map_or(String::new(), |m| m.name.clone()),
                ));
            }
        }
        Action::Coordinates => {
            if key != 3 {
                p.text = Some((Edit::Coordinates, String::new()));
            }
        }
        Action::ReplacePlace(i) => {
            if key != 3 {
                let name = crate::bookmarks::list().get(i)?.name.clone();
                job = Some(Box::new(move || {
                    crate::bookmarks::capture(&g, &name, Some(i), false)
                }));
            }
        }
        Action::Travel(i) => {
            if key != 3 {
                job = Some(Box::new(move || crate::bookmarks::travel(&g, i)));
            }
        }
        Action::UndoTravel => {
            if key != 3 {
                job = Some(Box::new(move || crate::bookmarks::undo(&g)));
            }
        }
        Action::DeletePlace(i) => {
            if key != 3 {
                if p.delete.is_some_and(|t| t.elapsed().as_secs() < 3) {
                    p.page = Page::Bookmarks;
                    p.stack.clear();
                    job = Some(Box::new(move || crate::bookmarks::delete(i)));
                } else {
                    p.delete = Some(std::time::Instant::now());
                    return Some(Box::new(|| tr("Press again to delete").into()));
                }
            }
        }
        Action::BodyPage(page) => {
            if key != 3 {
                p.push(Page::Body(page));
            }
        }
        Action::Body(edit) => {
            if key == 5
                && matches!(
                    edit,
                    crate::bodyshape::Edit::Body(_)
                        | crate::bodyshape::Edit::Face(_)
                        | crate::bodyshape::Edit::Fit(_)
                        | crate::bodyshape::Edit::Bounce(_)
                        | crate::bodyshape::Edit::Size
                        | crate::bodyshape::Edit::Macro(_)
                )
            {
                return None;
            }
            job = Some(Box::new(move || crate::bodyshape::edit(edit, step)));
        }
        Action::WeatherGroup(i) => {
            if key != 3 {
                p.push(Page::WeatherGroup(i));
            }
        }
        Action::Weather(edit) => {
            use crate::weather::Edit;
            let edit = match edit {
                Edit::Rain(_) => Edit::Rain(step),
                Edit::Wind(_) => Edit::Wind(step),
                Edit::Snow(_) => Edit::Snow(step),
                _ if key == 3 => {
                    return None;
                }
                other => other,
            };
            job = Some(Box::new(move || {
                let r = crate::weather::edit(edit);
                refresh();
                r
            }));
        }
        Action::Slot(slot) => {
            let choices: Vec<_> = std::iter::once(0)
                .chain(
                    weapons::validated()
                        .iter()
                        .filter(|w| weapons::carry_kind(w.hash) == SLOT_KIND[slot])
                        .map(|w| w.hash),
                )
                .collect();
            let at = choices
                .iter()
                .position(|h| *h == p.slots[slot])
                .unwrap_or(0);
            p.slots[slot] = choices[(at as i32 + step).rem_euclid(choices.len() as i32) as usize];
        }
        Action::Profile(who) => {
            if is_enter {
                let pick = p.profiles[who];
                job = Some(Box::new(move || crate::progress::profile(who, pick)));
            } else {
                p.profiles[who] = (p.profiles[who] as i32 + step).clamp(0, 4) as usize;
            }
        }
        Action::Score(who) => {
            p.scores[who] = (p.scores[who] + step as f32).clamp(-100., 10.);
            let score = p.scores[who];
            job = Some(Box::new(move || crate::progress::score(who, score)));
        }
        Action::Relation => p.relation = (p.relation + step).clamp(0, 100),
        Action::TrainingLead(who) => {
            if key != 3 {
                p.push(Page::TrainingLead(who));
                job = Some(Box::new(move || {
                    crate::training::prime_who(who);
                    refresh();
                    String::new()
                }));
            }
        }
        Action::TrainingLevel(who, skill) => {
            if !is_enter {
                job = Some(Box::new(move || {
                    let r = crate::training::change_level(who, skill, step);
                    refresh();
                    r
                }));
            }
        }
        Action::TrainingSessions(who, skill) => {
            if !is_enter {
                job = Some(Box::new(move || {
                    let r = crate::training::change_sessions(who, skill, step);
                    refresh();
                    r
                }));
            }
        }
        Action::TrainingPoints(who, skill) => {
            if key != 3 {
                match crate::training::current(who).map(|v| v[skill]) {
                    Some(v) => {
                        p.text = Some((
                            Edit::TrainingPoints(who, skill, v.level),
                            v.points.to_string(),
                        ));
                    }
                    None => {
                        job = Some(Box::new(|| {
                            crate::menu::notify(tr("Training data is not ready.").into());
                            String::new()
                        }));
                    }
                }
            }
        }
        Action::TrainingLock(who, skill) => {
            job = Some(Box::new(move || {
                let r = crate::training::toggle_lock(who, skill);
                refresh();
                r
            }));
        }
        Action::TrainingMaxOut(who) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::training::max_out(who);
                    refresh();
                    r
                }));
            }
        }
        Action::HashText => {
            if key != 3 {
                p.text = Some((Edit::HashText, crate::hashspawn::text()));
            }
        }
        Action::HashKind => {
            if !is_enter {
                job = Some(Box::new(move || {
                    crate::hashspawn::cycle_kind(&g, step);
                    refresh();
                    String::new()
                }));
            }
        }
        Action::HashSpawnVehicle => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::spawn_vehicle(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashSpawnPed => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::spawn_ped(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashBecome => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::become_ped(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashSpawnObject => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::spawn_object(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashWear => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::wear(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashTakeOff => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::take_off(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashWearSelected => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::wear_selected(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashFitPart => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::fit_part(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashGiveWeapon => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::give_weapon(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashApplyPreset => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::apply_preset(&g);
                    refresh();
                    r
                }));
            }
        }
        Action::HashFreeze => {
            if key != 3 {
                crate::hashspawn::toggle_freeze();
                p.rebuild();
            }
        }
        Action::HashDeleteLast => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::delete_objects(false);
                    refresh();
                    r
                }));
            }
        }
        Action::HashDeleteAll => {
            if key != 3 {
                job = Some(Box::new(move || {
                    let r = crate::hashspawn::delete_objects(true);
                    refresh();
                    r
                }));
            }
        }
        Action::HashClear => {
            if key != 3 {
                job = Some(Box::new(move || {
                    crate::hashspawn::clear_text(&g);
                    refresh();
                    String::new()
                }));
            }
        }
        Action::HashOpenResults => {
            if key != 3 {
                p.push(Page::HashResults);
            }
        }
        Action::HashOpenRecent => {
            if key != 3 {
                p.push(Page::HashRecent);
            }
        }
        Action::HashClearRecent => {
            if key != 3 {
                crate::hashspawn::clear_recent();
                p.rebuild();
            }
        }
        Action::HashLoadResult(i) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    crate::hashspawn::load_result(&g, i);
                    if let Some(p) = PANEL.lock().unwrap().as_mut() {
                        if let Some((page, sel)) = p.stack.pop() {
                            p.page = page;
                            p.selected = sel;
                        }
                    }
                    refresh();
                    String::new()
                }));
            }
        }
        Action::HashLoadRecent(i) => {
            if key != 3 {
                job = Some(Box::new(move || {
                    crate::hashspawn::load_recent(&g, i);
                    if let Some(p) = PANEL.lock().unwrap().as_mut() {
                        if let Some((page, sel)) = p.stack.pop() {
                            p.page = page;
                            p.selected = sel;
                        }
                    }
                    refresh();
                    String::new()
                }));
            }
        }
        Action::HashOpenClothing => {
            if key != 3 {
                p.push(Page::HashSpawn);
                job = Some(Box::new(move || {
                    crate::hashspawn::prime(&g);
                    crate::hashspawn::preset_kind(&g, crate::hashspawn::CLOTH);
                    refresh();
                    String::new()
                }));
            }
        }
        _ if key == 3 => {}
        Action::Builder => {
            p.editing = None;
            p.load_slots(&INVENTORY.lock().unwrap());
            p.push(Page::Builder);
        }
        Action::Current => {
            p.text = Some((
                Edit::Current,
                format!("{} {}", tr("Loadout"), weapons::saved_loadouts().len() + 1),
            ))
        }
        Action::Apply(l, keep) => {
            job = Some(Box::new(move || {
                let result = weapons::apply_loadout_keep(&g, &l, keep);
                if let Some(l) = weapons::current_loadout(&g, String::new()) {
                    *INVENTORY.lock().unwrap() = l.weapons;
                }
                refresh();
                result
            }))
        }
        Action::Saved(i) => p.push(Page::Saved(i)),
        Action::SaveBuilder => {
            p.text = Some((
                Edit::Builder,
                format!("{} {}", tr("Loadout"), weapons::saved_loadouts().len() + 1),
            ))
        }
        Action::SaveChanges => {
            if let Some(i) = p.editing
                && let Some(l) = weapons::saved_loadouts().get(i)
            {
                let built = p.loadout();
                let name = l.name.clone();
                job = Some(Box::new(move || save(built, name, Some(i))));
            }
        }
        Action::FromCurrent => {
            job = Some(Box::new(move || {
                if let Some(l) = weapons::current_loadout(&g, String::new()) {
                    *INVENTORY.lock().unwrap() = l.weapons.clone();
                    if let Some(p) = PANEL.lock().unwrap().as_mut() {
                        p.load_slots(&l.weapons);
                    }
                }
                refresh();
                String::new()
            }))
        }
        Action::Clear => p.slots = [0; 6],
        Action::Edit => {
            if let Page::Saved(i) = p.page
                && let Some(l) = weapons::saved_loadouts().get(i)
            {
                p.load_slots(&l.weapons);
                p.editing = Some(i);
                p.push(Page::Builder);
            }
        }
        Action::Overwrite => {
            if let Page::Saved(i) = p.page
                && let Some(l) = weapons::saved_loadouts().get(i)
            {
                let name = l.name.clone();
                job = Some(Box::new(move || {
                    weapons::current_loadout(&g, name.clone()).map_or_else(
                        || tr("Trainer action failed").into(),
                        |l| save(l, name, Some(i)),
                    )
                }));
            }
        }
        Action::Rename => {
            if let Page::Saved(i) = p.page
                && let Some(l) = weapons::saved_loadouts().get(i)
            {
                p.text = Some((Edit::Rename(i), l.name.clone()));
            }
        }
        Action::Delete => {
            if p.delete.is_some_and(|at| at.elapsed().as_secs() < 3) {
                if let Page::Saved(i) = p.page {
                    let mut saved = weapons::saved_loadouts();
                    if i < saved.len() {
                        saved.remove(i);
                        job = Some(Box::new(move || {
                            if weapons::save_loadouts(&saved) {
                                tr("Deleted").into()
                            } else {
                                tr("Trainer action failed").into()
                            }
                        }));
                    }
                    p.page = Page::Loadouts;
                    p.stack.clear();
                    p.selected = 0;
                }
            } else {
                p.delete = Some(std::time::Instant::now());
                job = Some(Box::new(|| tr("Press Delete again to confirm").into()));
            }
        }
        Action::ProfileLock(who) => {
            job = Some(Box::new(move || {
                let result = crate::progress::toggle_profile_lock(who);
                crate::settings::save();
                result
            }))
        }
        Action::SetRelation => {
            let points = p.relation;
            job = Some(Box::new(move || crate::progress::relationship(&g, points)));
        }
        Action::RelationLock => {
            job = Some(Box::new(move || {
                let result = crate::progress::toggle_relation_lock(&g);
                crate::settings::save();
                result
            }))
        }
        Action::Failsafe(i) => {
            if is_enter {
                job = Some(match i {
                    0 => crate::failsafe::restore(g, 0, false),
                    1 => crate::failsafe::restore(g, 1, false),
                    2 => crate::failsafe::restore(g, 0, true),
                    3 => crate::failsafe::restore(g, 1, true),
                    4 => crate::failsafe::restore_both(g),
                    _ => Box::new(move || crate::failsafe::save_current(g)),
                });
            }
        }
        Action::Reset(i) => {
            if is_enter {
                let which = i;
                job = Some(Box::new(move || crate::reset::activate(g, which)));
            }
        }
        Action::Info => {}
    }
    p.rebuild();
    job
}

pub fn open_director(_g:Game)->Job{show(Page::Director);Box::new(String::new)}

pub fn open_speedometer(_g:Game)->Job{show(Page::Speedometer);Box::new(String::new)}

pub fn open_visuals(_g:Game)->Job{show(Page::Visuals(0));Box::new(String::new)}

pub fn open_bindings(_g:Game)->Job{show(Page::Bindings);Box::new(String::new)}
pub fn run_bound(g:Game,target:&serde_json::Value)->Option<Job>{
    let page:Page=serde_json::from_value(target.get("feature")?.clone()).ok()?;
    let label=target.get("row")?.as_str()?;
    let previous=PANEL.lock().unwrap().take();show(page);
    let located={let mut ps=PANEL.lock().unwrap();let p=ps.as_mut()?;
        if let Some(slots)=target.get("slots").and_then(|v|serde_json::from_value(v.clone()).ok()){p.slots=slots;}
        p.editing=target.get("editing").and_then(|v|v.as_u64()).map(|v|v as usize);
        crate::lang::english(||p.rebuild());let found=p.rows.iter().position(|r|r.label==label);if let Some(i)=found{p.selected=i;}p.rebuild();found.is_some()};
    if !located{*PANEL.lock().unwrap()=previous;return None}
    let job=key(g,5,"");let show_menu=PANEL.lock().unwrap().as_ref().is_some_and(|p|p.page!=page||p.text.is_some());
    if show_menu{crate::menu::open_bound();}else{*PANEL.lock().unwrap()=previous;}
    Some(job.unwrap_or_else(||Box::new(String::new)))
}

pub fn open_guards(_g:Game)->Job{show(Page::Guards);Box::new(String::new)}
pub fn open_remember(_g:Game)->Job{show(Page::Remember);Box::new(String::new)}
pub(crate) fn dismiss(){crate::bodyshape::close();crate::training::leave();*PANEL.lock().unwrap()=None;}
