// Native compatibility backend for zlarp trainer. Upstream functional sources
// retain their notices in kerosene/src; UI, language and lifetime belong to zlarp.
#include "kerosene.h"
#include <deque>
#include <memory>
#include <sstream>
#include <psapi.h>
#include <tlhelp32.h>

struct Host {
    void (*native)(uint64_t, const uint64_t*, size_t, uint64_t*);
    bool (*exists)(uint64_t);
    const char* (*translate)(const char*, const char*, const char*);
    void (*log)(const char*);
    void (*toast)(const char*);
    bool (*key)(int);
    bool (*pad)(util::Pad*);
    bool (*focused)();
    void (*begin)(const char*, const char*, const char*, int, int, bool, bool, bool);
    void (*row)(const char*, const char*, const char*, int, int, bool);
    void (*rect)(float,float,float,float,uint32_t);
    void (*text)(const char*,float,float,float,uint32_t,int);
    void (*end)();
    void (*block)(uint32_t);
};
static Host host{};
static void* gameBase = nullptr;
static uint32_t gameVersion = 0;
static std::wstring storage;
HMODULE g_module = nullptr;
bool g_unloaded = false;
static void* caller = nullptr;
static void* mainFiber = nullptr;
static void* jobFiber = nullptr;
static DWORD ownerThread = 0;
static bool stopped = false;
static bool initialized = false;
static uint64_t noticeUntil=0;
static uint64_t wakeMain = 0, wakeJob = 0;
static void* activeFiber = nullptr;
struct Command { int kind, index, arg; std::string text; };
static std::deque<Command> commands;
static std::deque<std::string> notices;
static uint64_t nativeId = 0;
static std::vector<uint64_t> nativeArgs;
static uint64_t nativeResult[16]{};
static bool visible = false;
static int selected = 0;
static float viewportHeight = 1080, aspect = 16.f/9.f;
static bool held[256]{}, edge[256]{};
static int pressedMods[256]{};
static int padBits = 0, padEdges = 0;
static int captureMods = 0;

extern "C" {
void* getGameBase() { return gameBase; }
uint32_t getGameVersion() { return gameVersion; }
uint32_t getHookVersion() { return 0x000303; }
void logLine(const char* s) { if (host.log) host.log(s); }
void showNotification(const char* s) { if (notices.size() == 8) notices.pop_front(); notices.emplace_back(s ? s : ""); noticeUntil=GetTickCount64()+5000; if (host.toast) host.toast(s); }
void nativeInit(uint64_t id) { nativeId = id; nativeArgs.clear(); }
void nativePush64(uint64_t value) { if (nativeArgs.size() < 32) nativeArgs.push_back(value); }
uint64_t* nativeCall() { std::fill(std::begin(nativeResult),std::end(nativeResult),0); if(host.native) { __try { host.native(nativeId,nativeArgs.data(),nativeArgs.size(),nativeResult); } __except(EXCEPTION_EXECUTE_HANDLER) { std::fill(std::begin(nativeResult),std::end(nativeResult),0); } } return nativeResult; }
BOOL nativeExists(uint64_t id) { return host.exists && host.exists(id); }
void scriptWait(DWORD ms) {
    if (!caller || !activeFiber) return;
    const auto now = GetTickCount64();
    (activeFiber == mainFiber ? wakeMain : wakeJob) = now + ms;
    SwitchToFiber(caller);
}
void scriptRegister(HMODULE, void(*)()) {}
void scriptUnregister(HMODULE) {}
void keyboardHandlerRegister(KeyboardHandler) {}
void keyboardHandlerUnregister(KeyboardHandler) {}
BOOL spawnObject(uint64_t, Vector3, Object*) { return FALSE; }
// vspawn owns the actual task/program bootstrap; no external ViceHook is required.
// Its failure remains a failure, rather than recursively calling itself here.
BOOL spawnVehicle(uint64_t, Vector3, float, Vehicle*) { return FALSE; }
BOOL spawnPed(uint64_t, Vector3, float, Ped*) { return FALSE; }
void blockGameInput(uint32_t what) { if(host.block) host.block(what); }
BOOL gameInView() { return host.focused && host.focused(); }
BOOL getPadState(VhPad* out) { return host.pad && host.pad(reinterpret_cast<util::Pad*>(out)); }
int getHookKey(int) { return 0; }
BOOL setHookKey(int,int) { return FALSE; }
void requestPluginReload() {}
int createTexture(const char*) { return -1; }
void drawImage(int,float,float,float,float,float) {}
void drawRect(float x,float y,float w,float h,uint32_t color) { if(host.rect) host.rect(x,y,w,h,color); }
void drawText(const char* s,float x,float y,float size,uint32_t color,int align) { if(host.text) host.text(s,x,y,size,color,align); }
}
namespace util { std::wstring trainerDataDir() { return storage; } }
namespace pads {
bool readHid(util::Pad*,int*) { return false; } // host already merges SDL/XInput/PS inputs
int connectedFamily() { return 0; }
void padSeen() {}
void block(uint32_t what) { blockGameInput(what); }
bool blockKey(int vk) { if (host.block) host.block(0x10000u | uint32_t(vk)); return host.block != nullptr; }
// 0.12.0: Kerosene asks the pad reader to hide the buttons from the game while a camera mode has the stick
// (Spooner, detached freecam, ghost, noclip). The zlarp host merges the pads itself and does not expose that
// filter, so the request is recorded and `cameraPadKept` says plainly that it is not reaching the game.
static bool cameraPadOn = false; static ULONGLONG cameraPadUntil = 0;
void keepCameraPad(bool rightStick) { (void)rightStick; cameraPadOn = true; cameraPadUntil = GetTickCount64() + 400; }
bool cameraPadKept() { if (cameraPadOn && GetTickCount64() > cameraPadUntil) cameraPadOn = false; return false; }
}
namespace i18n {
std::string tr(std::string_view source) { const std::string s(source); return host.translate ? host.translate("",s.c_str(),s.c_str()) : s; }
std::string name(const char* domain,std::string_view id,std::string_view fallback) {
    const std::string i(id), f(fallback); return host.translate ? host.translate(domain,i.c_str(),f.c_str()) : f;
}
std::string nameHash(const char* domain,uint32_t id,std::string_view fallback) { char s[16]; snprintf(s,sizeof(s),"0X%08X",id); return name(domain,s,fallback); }
std::string heading(std::string_view s) { return tr(s); }
const std::string& language() { static const std::string language="shared"; return language; }
const char* plural(long long n) { return n==1 || std::string(host.translate("@locale","",""))!="en" ? "" : "s"; }
// zlarp owns language selection: one shared language, so the C++ settings page lists one entry and a change
// request is refused rather than switching a second selector on.
bool load() { return true; }
bool setLanguage(const std::string&) { return false; }
std::vector<std::string> languages() { return {"English (zlarp)"}; }
int languageIndex(std::string_view) { return 0; }
const char* languageCode(int) { return "en-US"; }
}
namespace ui {
Settings settings;
static std::vector<std::unique_ptr<Menu>> menus;
static std::vector<int> stack;
static std::function<void(const std::string&)> typing;
static std::function<void(int)> capture;
static std::function<void(int,int)> picker;
static std::string prompt, input;
const char* const kAccentNames[] = {"zlarp"};
const int kAccentCount=1, kChristmasAccent=0;
static Item& addItem(Menu& m,Type t,std::string l,std::string d) { m.items.emplace_back(); auto& it=m.items.back(); it.type=t; it.label=std::move(l); it.desc=std::move(d); return it; }
Menu& Menu::action(std::string l, std::string d, std::function<void()> fn) {
    addItem(*this, Type::Action, std::move(l), std::move(d)).fn = std::move(fn);
    return *this;
}
Menu& Menu::toggle(std::string l, bool* v, std::string d, std::function<void()> c) {
    Item& it = addItem(*this, Type::Toggle, std::move(l), std::move(d));
    it.b = v; it.fn = std::move(c);
    return *this;
}
Menu& Menu::integer(std::string l, int* v, int mn, int mx, int step, const char* f, std::string d, std::function<void()> c) {
    Item& it = addItem(*this, Type::Int, std::move(l), std::move(d));
    it.i = v; it.imin = mn; it.imax = mx; it.istep = step; it.fmt = f; it.fn = std::move(c);
    return *this;
}
Menu& Menu::real(std::string l, float* v, float mn, float mx, float step, const char* f, std::string d, std::function<void()> c) {
    Item& it = addItem(*this, Type::Float, std::move(l), std::move(d));
    it.f = v; it.fmin = mn; it.fmax = mx; it.fstep = step; it.fmt = f; it.fn = std::move(c);
    return *this;
}
Menu& Menu::list(std::string l, int* idx, std::vector<std::string> o, std::string d, std::function<void()> c) {
    Item& it = addItem(*this, Type::List, std::move(l), std::move(d));
    it.i = idx; it.opts = std::move(o); it.fn = std::move(c);
    return *this;
}
Menu& Menu::link(std::string l, int target, std::string d, std::function<void()> before) {
    Item& it = addItem(*this, Type::Link, std::move(l), std::move(d));
    it.target = target; it.fn = std::move(before);
    return *this;
}
Menu& Menu::info(std::string l, std::string d, std::function<std::string()> v) {
    addItem(*this, Type::Info, std::move(l), std::move(d)).value = std::move(v);
    return *this;
}
Menu& Menu::exp() { if (!items.empty()) items.back().badge = Badge::Exp; return *this; }
Menu& Menu::na() { if (!items.empty()) items.back().badge = Badge::NA; return *this; }
Menu& Menu::val(std::function<std::string()> v) { if (!items.empty()) items.back().value = std::move(v); return *this; }
Menu& Menu::right(std::function<void()> fn, std::string hint) { if(!items.empty()){items.back().onRight=std::move(fn);items.back().rightHint=std::move(hint);}return *this; }
Menu& Menu::noWrap() { if (!items.empty()) items.back().wrap = false; return *this; }
Menu& Menu::onEnter(std::function<void()> fn) { if (!items.empty()) items.back().enter = std::move(fn); return *this; }
Menu& Menu::noSave() { if (!items.empty()) items.back().remember = false; return *this; }
Menu& Menu::quietRestore() { if (!items.empty()) items.back().quiet = true; return *this; }
Menu& Menu::saveAs(std::string key) { if (!items.empty()) items.back().key = std::move(key); return *this; }
Menu& Menu::markNew(const char* version) { if (!items.empty()) items.back().newIn = version; return *this; }
Menu& Menu::rememberUnder(const char* page) { if (!items.empty()) items.back().rememberAs = page; return *this; }


int create(const char* title,const char* image) { auto m=std::make_unique<Menu>(); m->title=title?title:""; m->image=image?image:""; menus.push_back(std::move(m)); return int(menus.size()-1); }
Menu& get(int id) { return *menus.at(size_t(id)); }
int menuCount() { return int(menus.size()); }
int currentMenu() { return stack.empty()?0:stack.back(); }
std::string pageName(int id) { const auto& m=get(id); return m.image.empty()?m.title:m.image; }
void rebuildMenu(int id) { if(id<0||id>=menuCount()) return; auto& m=get(id); if(m.rebuild) { m.items.clear(); m.rebuild(m); remember::pageBuilt(id); } }
void push(int id) { if(id<0||id>=menuCount()) return; stack.push_back(id); selected=0; rebuildMenu(id); }
void pop() { if(stack.size()>1) { stack.pop_back(); selected=0; rebuildMenu(currentMenu()); } else visible=false; }
void open() { visible=true; if(stack.empty()) push(0); else rebuildMenu(currentMenu()); }
void close() { visible=false; capture={}; typing={}; picker={}; remember::changed(); }
bool isOpen() { return visible; }
void refresh() { rebuildMenu(currentMenu()); }
bool hidden() { return settings.cleanMode&&!visible; }
void textInput(const std::string& p,const std::string& initial,std::function<void(const std::string&)> done) { prompt=p; input=initial; typing=std::move(done); }
bool textInputActive() { return bool(typing); }
void captureKey(std::function<void(int)> done) { capture=std::move(done); prompt="Press a key or controller combination"; }
void captureAnyKey(std::function<void(int)> done) { captureKey(std::move(done)); }
bool capturingKey() { return bool(capture); }
bool captureLonePad() { return false; }
void pickRow(std::function<void(int,int)> done) { picker=std::move(done); visible=true; }
bool pickingRow() { return bool(picker); }
void cancelPick() { picker={}; }
bool keyDown(int vk) { return vk>0&&vk<256&&held[vk]; }
bool keyPressed(int vk) { return vk>0&&vk<256&&edge[vk]&&!typing&&!capture; }
int modsNow() { return (keyDown(VK_CONTROL)?kModCtrl:0)|(keyDown(VK_MENU)?kModAlt:0)|(keyDown(VK_SHIFT)?kModShift:0); }
int keyMods(int vk) { return vk>0&&vk<256?pressedMods[vk]:0; }
int capturedMods() { return captureMods; }
std::string modsName(int m) { return std::string(m&kModCtrl?"Ctrl+":"")+(m&kModAlt?"Alt+":"")+(m&kModShift?"Shift+":""); }
std::string keyName(int vk) { if(vk<=0) return "None"; if(vk>='0'&&vk<='Z') return std::string(1,char(vk)); if(vk>=VK_F1&&vk<=VK_F24) return "F"+std::to_string(vk-VK_F1+1); switch(vk) { case VK_SPACE:return "Space";case VK_INSERT:return "Insert";case VK_HOME:return "Home";case VK_END:return "End";case VK_PRIOR:return "Page Up";case VK_NEXT:return "Page Down";case VK_DELETE:return "Delete";case VK_TAB:return "Tab";default:return "0x"+util::fmt("%02X",vk); } }
int keyFromName(const std::string& name) { const auto n=util::upper(util::trim(name)); if(n=="NONE"||n=="AUTO") return 0; for(int i=1;i<256;++i) if(util::upper(keyName(i))==n) return i; return int(strtol(n.c_str(),nullptr,0)); }
std::string bindKeyName(int vk) { return keyName(vk); }
int bindKeyFromName(const std::string& s) { return keyFromName(s); }
bool reservedKey(int vk,std::string* who) { const bool used=(vk>=VK_F5&&vk<=VK_F10)||vk==VK_F12||vk==VK_LWIN||vk==VK_RWIN; if(used&&who)*who="zlarp";return used; }
Layer layer() { return Layer::Larp; }
bool underDarner() { return false; }
bool underMiniXS() { return false; }
const char* layerName() { return "zlarp"; }
int autoHotkey(Hotkey h) { return h==Hotkey::Menu?VK_F4:h==Hotkey::Spooner?VK_HOME:0; }
int hotkey(Hotkey h) { const int k=settings.keys[int(h)]; return k<0?0:k?k:autoHotkey(h); }
const char* hotkeyLabel(Hotkey h) { static const char* labels[]={"Open / Close Menu","Clean Recording Mode","Ghost Observer","Noclip","First Person","Teleport to Waypoint","Undo Last Teleport","Auto Drive","Vehicle Jump","Restore Original Character","Spooner Mode","Reload Plugins"};return labels[int(h)]; }
const char* hotkeyIniKey(Hotkey h) { static const char* keys[]={"menu_key","clean_key","ghost_key","noclip_key","first_person_key","waypoint_key","undo_teleport_key","auto_drive_key","vehicle_jump_key","restore_character_key","spooner_key","reload_plugins_key"};return keys[int(h)]; }
int vhKey(int) { return 0; }
bool vhKeysChangeable() { return false; }
bool vhSetKey(int,int) { return false; }
bool vhReload() { return false; }
bool vhReloadable() { return false; }
int padCombo(Hotkey h) { return settings.pads[int(h)]; }
static const std::pair<int,const char*> padNames[]={{1,"Up"},{2,"Down"},{4,"Left"},{8,"Right"},{16,"Menu"},{32,"View"},{64,"LS"},{128,"RS"},{256,"LB"},{512,"RB"},{1024,"LT"},{2048,"RT"},{4096,"A"},{8192,"B"},{16384,"X"},{32768,"Y"}};
std::string padComboName(int combo,bool) { std::string s;for(const auto& p:padNames)if(combo&p.first){if(!s.empty())s+="+";s+=p.second;}return s.empty()?"None":s; }
std::string padButtonName(int bit) { for(const auto& p:padNames)if(bit==p.first)return p.second; return ""; }
int padComboFromName(const std::string& s) { int bits=0,n=0;for(const auto& token:util::split(util::upper(s),'+')) for(const auto& p:padNames)if(util::trim(token)==util::upper(p.second)){bits|=p.first;++n;}return n==2?bits:0; }
bool reservedPad(int combo,std::string* who) { if(combo==(512|8)) { if(who)*who="zlarp";return true;}return false; }
bool padComboHeld(int combo) { return combo&&(padBits&combo)==combo; }
bool padComboPressed(int combo) { return !typing&&!capture&&padComboHeld(combo)&&(padEdges&combo)!=0; }
bool hotkeyPressed(Hotkey h) { return !visible&&((!reservedKey(hotkey(h),nullptr)&&keyPressed(hotkey(h)))||padComboPressed(padCombo(h))); }
bool runnable(const Item& it) { return it.badge!=Badge::NA&&it.type!=Type::Info&&(settings.experimental||it.badge!=Badge::Exp); }
bool runRow(int menu,int index) {
    if(menu<0||menu>=menuCount())return false;
    auto& m=get(menu);if(index<0||index>=int(m.items.size()))return false;
    // Copy callbacks before invoking: dynamic rebuilds may replace the item vector.
    Item it=m.items[size_t(index)];if(!runnable(it))return false;
    if(picker&&it.type!=Type::Link){auto done=std::move(picker);picker={};done(menu,index);return true;}
    switch(it.type){
    case Type::Link:if(it.fn)it.fn();push(it.target);visible=true;return true;
    case Type::Toggle:if(it.b)*it.b=!*it.b;break;
    case Type::Int:if(it.i)*it.i=std::min(it.imax,std::max(it.imin,*it.i+it.istep));break;
    case Type::Float:if(it.f)*it.f=std::min(it.fmax,std::max(it.fmin,*it.f+it.fstep));break;
    case Type::List:if(it.enter){it.enter();return true;}if(it.i&&!it.opts.empty())*it.i=(*it.i+1)%int(it.opts.size());break;
    default:break;}
    if(it.fn)it.fn();remember::changed();return true;
}
void step(int index,int delta,bool secondary) {
    auto& m=get(currentMenu());if(index<0||index>=int(m.items.size()))return;Item it=m.items[index];if(!runnable(it))return;
    if(secondary&&it.onRight){it.onRight();return;}
    if(it.type==Type::Int&&it.i)*it.i=std::clamp(*it.i+delta*it.istep,it.imin,it.imax);
    else if(it.type==Type::Float&&it.f)*it.f=std::clamp(*it.f+float(delta)*it.fstep,it.fmin,it.fmax);
    else if(it.type==Type::List&&it.i&&!it.opts.empty()){int n=int(it.opts.size()),v=*it.i+delta;*it.i=it.wrap?(v%n+n)%n:std::clamp(v,0,n-1);}
    else if(it.type==Type::Toggle&&it.b)*it.b=!*it.b;
    else return;
    if(it.fn)it.fn();remember::changed();
}
std::string value(const Item& it) {
    if(it.value)return it.value();char buf[256]{};
    if(it.b)return i18n::tr(*it.b?"On":"Off");
    if(it.type==Type::List&&it.i&&!it.opts.empty())return i18n::tr(it.opts[std::clamp(*it.i,0,int(it.opts.size()-1))]);
    if(it.type==Type::Int&&it.i)snprintf(buf,sizeof(buf),it.fmt?it.fmt:"%d",*it.i);
    if(it.type==Type::Float&&it.f)snprintf(buf,sizeof(buf),it.fmt?it.fmt:"%.2f",*it.f);
    return buf;
}
void publish() {
    if(menus.empty())return;
    const auto& m=get(currentMenu());std::string status=jobs::busy()?i18n::tr(jobs::current()):jobs::queued()?i18n::tr("Working..."):"";
    if(status.empty()&&GetTickCount64()<noticeUntil&&!notices.empty())status=notices.back();
    host.begin(i18n::tr(m.title).c_str(),status.c_str(),(typing||capture)?(i18n::tr(prompt)+(typing?": "+input:"")).c_str():"",currentMenu(),int(stack.size()),typing||capture,visible,jobs::busy()||jobs::queued()>0);
    for(int i=0;i<int(m.items.size());++i){const auto& it=m.items[i];if(!m.filter.empty() && util::lower(i18n::tr(it.label)+" "+it.label).find(util::lower(m.filter))==std::string::npos)continue;host.row(i18n::tr(it.label).c_str(),i18n::tr(it.desc).c_str(),i18n::tr(value(it)).c_str(),i,int(it.type),runnable(it));}
    host.end();
}
void command(const Command& c) {
    if(c.kind==0){visible=c.arg!=0;if(visible)open();else close();return;}
    if(c.kind==4){viewportHeight=float(c.index);aspect=float(c.arg)/10000.f;return;}
    if(c.kind==5){
        if(capture){if(c.index==VK_BACK){capture={};return;}captureMods=modsNow();auto done=std::move(capture);capture={};done(c.index==VK_ESCAPE?kCaptureClear:c.index);return;}
        if(typing){if(c.index==VK_ESCAPE){typing={};return;}if(c.index==VK_RETURN){auto done=std::move(typing);typing={};done(input);return;}if(c.index==VK_BACK){if(!input.empty()){size_t p=input.size()-1;while(p>0&&(uint8_t(input[p])&0xc0)==0x80)--p;input.erase(p);}return;}if(input.size()<256)input+=c.text;return;}
    }
    if(c.kind==6){if(typing){input=c.text;auto done=std::move(typing);typing={};done(input);}return;}
    if(c.kind==7){textInput("Search",get(currentMenu()).filter,[](const std::string& text){get(currentMenu()).filter=text;});return;}
    if(c.kind==3){if(typing||capture){typing={};capture={};return;}pop();return;}
    if(c.kind==1)runRow(currentMenu(),c.index);
    if(c.kind==2)step(c.index,c.arg,c.arg>0);
}
std::string seenNewList(){return "";}void setSeenNewList(const std::string&){}void markAllNewSeen(){}int unseenNewCount(){return 0;}
static bool captureHidden=false; void hideFromCapture(bool on) {captureHidden=on;} int captureState(){return captureHidden?1:0;}
float PX(float x){return x/(viewportHeight*aspect);}float PY(float y){return y/viewportHeight;}float winAspect(){return aspect;}
uint32_t accent(){return 0x76B9FFFF;}uint32_t accent2(){return 0x76B9FFFF;}
void rect(float x,float y,float w,float h,uint32_t c){drawRect(x,y,w,h,c);}void text(const std::string& s,float x,float cy,float size,uint32_t c,int a){drawText(s.c_str(),x,cy-size*.5f,size,c,a);}
std::vector<std::string> themeNames(){return {"zlarp"};}int themeCount(){return 1;}std::string themeFile(int){return "";}int themeByFile(const std::string&){return -1;}int reloadThemes(){return 1;}
// 0.12.0: the Spooner's object browser draws its panel with the menu's look. The zlarp host owns the overlay's
// theme, so this is a neutral dark panel in the host accent, sized to the host's row metrics.
const PanelLook& panelLook() {
    static const PanelLook look{
        0xF0101016u, 0xE014141Au, 0xE0181820u, 0x14FFFFFFu, 0xE01C1C26u, 0xE0101016u, 0x33FFFFFFu,
        0xFFF2F2F2u, 0xFF76B9FFu, 0xFFB0B0B8u, 0xFF808088u, 0x5576B9FFu, 0x80000000u,
        0.070f, 0.045f, 0.038f, 0.020f, 0.030f, 0.024f, 0.019f, 0.017f, 0.015f, 0.016f,
    };
    return look;
}
float textWidth(const std::string& s, float size) { return float(s.size()) * size * 0.55f; }
std::string fitText(const std::string& s, float maxW, float size) {
    if (textWidth(s, size) <= maxW) return s;
    std::string out = s;
    while (!out.empty() && textWidth(out, size) + textWidth("...", size) > maxW) {
        size_t cut = out.size() - 1;
        while (cut > 0 && (uint8_t(out[cut]) & 0xC0) == 0x80) --cut;
        out.erase(cut);
    }
    return out + "...";
}
void panelHGrad(float x, float y, float w, float h, uint32_t l, uint32_t r) {
    const auto mix = [](uint32_t a, uint32_t b) {
        uint32_t out = 0;
        for (int sh = 0; sh < 32; sh += 8) out |= (((a >> sh) & 0xFF) + ((b >> sh) & 0xFF)) / 2u << sh;
        return out;
    };
    rect(x, y, w, h, mix(l, r));
}
void panelVGrad(float x, float y, float w, float h, uint32_t top, uint32_t bot) { panelHGrad(x, y, w, h, top, bot); }
} // ui
namespace instance {
std::string status() { return "zlarp host (single trainer instance)"; }
void rescan() {
    // Load only DLLs/ASI files exposing kerosene_addon_init; keep their module
    // reference until teardown so queued callback addresses remain valid.
    static std::vector<std::wstring> loaded;
    {
        wchar_t exe[32768]{};GetModuleFileNameW(nullptr,exe,32768);
        std::wstring root=exe;auto slash=root.find_last_of(L"\\/");root=root.substr(0,slash+1)+L"mods\\";
        for(const auto& dir:std::vector<std::wstring>{storage+L"addons\\",root}){
            WIN32_FIND_DATAW f{};HANDLE find=FindFirstFileW((dir+L"*").c_str(),&f);
            if(find==INVALID_HANDLE_VALUE)continue;
            do{std::wstring file=f.cFileName;if(f.dwFileAttributes&FILE_ATTRIBUTE_DIRECTORY)continue;
                auto ext=file.find_last_of(L'.');if(ext==std::wstring::npos)continue;
                std::wstring suffix=file.substr(ext);std::transform(suffix.begin(),suffix.end(),suffix.begin(),::towlower);
                if(suffix!=L".asi"&&suffix!=L".dll")continue;
                const auto path=dir+file;
                if(std::find(loaded.begin(),loaded.end(),path)!=loaded.end())continue;
                HMODULE probe=LoadLibraryExW(path.c_str(),nullptr,DONT_RESOLVE_DLL_REFERENCES);
                const bool addon=probe&&GetProcAddress(probe,"kerosene_addon_init");if(probe)FreeLibrary(probe);
                if(addon&&std::find(loaded.begin(),loaded.end(),path)==loaded.end()&&LoadLibraryW(path.c_str()))loaded.push_back(path);
            }while(FindNextFileW(find,&f));FindClose(find);
        }
    }
    HMODULE mods[4096];DWORD bytes=0;if(!EnumProcessModules(GetCurrentProcess(),mods,sizeof(mods),&bytes))return;
    std::vector<uint64_t> present;
    for(size_t i=0;i<std::min<size_t>(bytes/sizeof(HMODULE),4096);++i){present.push_back(uint64_t(mods[i]));wchar_t path[32768]{};if(GetModuleFileNameW(mods[i],path,32768))addons::found(mods[i],path);}
    addons::reap(present);
}
}
// The update check (updates.cpp, excluded from this build): the host has no update channel of its own, so the
// switch is off and the row says so.
namespace updates {
bool& enabled() { static bool on = false; return on; }
void tick(double) {}
void checkNow() {}
State state() { return State::Unknown; }
std::string latestText() { return ""; }
std::string status() { return "zlarp"; }
bool newer(const std::string&, const std::string&) { return false; }
bool valid(const std::string&) { return false; }
}
static void inputTick() {
    for(int i=1;i<256;++i){const bool now=host.focused()&&host.key(i);edge[i]=now&&!held[i];held[i]=now;}
    for(int i=1;i<256;++i)if(edge[i])pressedMods[i]=ui::modsNow();
    util::Pad pad{};int bits=0;if(host.pad(&pad)){bits=pad.buttons;if(pad.leftTrigger>60)bits|=ui::kPadLT;if(pad.rightTrigger>60)bits|=ui::kPadRT;}padEdges=bits&~padBits;padBits=bits;
    if(ui::capture){for(int i=1;i<256;++i)if(edge[i]&&i!=VK_SHIFT&&i!=VK_CONTROL&&i!=VK_MENU){ui::command({5,i,0,{}});break;}if(ui::capture&&padEdges&&__popcnt(unsigned(padBits))==2){auto done=std::move(ui::capture);ui::capture={};done(ui::kPadCaptured|padBits);}}
}
static void buildMenus() {
    const int home=ui::create("Trainer", "trainer");
    const int wardrobeM=wardrobe::buildMenu();WAIT(0);
    const int animsM=anims::buildMenu();const int modelsM=peds::buildMenu();WAIT(0);
    const int playerM=player::buildMenu(wardrobeM,modelsM,animsM);const int weaponsM=weapons::buildMenu();WAIT(0);
    const int vehicleM=vehicles::buildOptions();const int locs=locations::buildMenu();const int teleportM=bookmarks::buildMenu();WAIT(0);
    const int vspawner=vehicles::buildSpawner();const int guards=bodyguards::buildMenu();const int spawner=ui::create("Spawner","spawner");
    ui::get(spawner).link("Vehicle Spawner",vspawner,"").link("Ped Spawner",peds::spawnerMenu(),"").link("Bodyguards",guards,"")
        .link("Spawn by Hash",hashspawn::buildMenu(),"Anything the game has, by its hash or name: vehicles, peds and animals (spawn or become), objects, clothing and accessories (wear), vehicle parts, weapons and presets.",[] { hashspawn::preset(hashspawn::kAuto); });
    const int time=world::buildTime();const int worldM=world::buildWorld(time);const int npcM=npc::buildMenu();WAIT(0);
    const int visualsM=visuals::buildMenu();const int creator=freecam::buildMenu();const int spoonerM=spooner::buildMenu();const int sandboxM=sandbox::buildMenu();const int mission=world::buildMission();const int addonsM=addons::buildMenu();const int settingsM=settingsm::buildMenu();
    ui::get(creator).toggle("Clean Recording Mode",&ui::settings.cleanMode,"Hide trainer overlays while recording").noSave();
    ui::get(home).rebuild=[=](ui::Menu& m){m.link("Player",playerM,"").link("Weapons & Equipment",weaponsM,"").link("Vehicles",vehicleM,"").link("Teleport",teleportM,"").link("Spawner",spawner,"").link("World",worldM,"").link("NPC Inspector",npcM,"").link("Visuals",visualsM,"").link("Creator & Freecam",creator,"").link("Spooner",spoonerM,"Place objects, vehicles and peds from a free camera: select, drag, turn, edit exactly, attach to vehicles.").link("Sandbox",sandboxM,"Tornado, Black Hole, Vehicle Gun, Super Punch, Ground Slam, Telekinesis, Car & Ped Rain, Meteor Shower, Earthquake and more: 24 toys for the world around you.").link("Mission",mission,"").link("Addons",addonsM,"").link("Trainer settings",settingsM,"");};
    (void)locs;ui::push(home);
}
static void __stdcall mainLoop(void*) {
    settingsm::load();keybinds::load();remember::load();speedometer::load();visuals::load();models::load();bookmarks::load();locations::load();buildMenus();remember::snapshotDefaults();initialized=true;
    double last=util::now(),scan=0;bool recovered=false;
    for(;;){
        const double now=util::now();const float dt=float(std::clamp(now-last,0.0,0.1));last=now;
        inputTick();
        while(!commands.empty()){auto c=std::move(commands.front());commands.pop_front();ui::command(c);}
        if(!recovered&&game::me().valid()){freecam::recoverAfterReload();noclip::recoverAfterReload();spooner::recoverAfterReload();sandbox::recoverAfterReload();recovered=true;}
        if(now>=scan){instance::rescan();scan=now+3;}
        if(ui::hotkeyPressed(ui::Hotkey::CleanMode))ui::settings.cleanMode=!ui::settings.cleanMode;
        keybinds::tick(now);bookmarks::tickHotkeys();models::validateSome(8);game::learnRotationUnits();game::trackAim(now);
        player::tick(now);trainingMenu::tick(now);criminal::tick(now);relation::tick(now);heat::tick(now);remember::tick(now);weapons::tick(now);vehicles::tick(now);vshop::tick(now);wardrobe::tick(now);teleport::tick(now);speedometer::tick(now);visuals::tick(now);peds::tick(now);wearlook::tick(now);failsafe::tick(now);game::transformTick(now);npc::tick(now);bodyguards::tick(now);world::tick(now);sandbox::tick(now);noclip::tick(now,dt);animals::tick(now);freecam::tick(now,dt);spooner::tick(now,dt);firstperson::tick(now);bodyshape::tick(now);addons::tick(now,dt);
        ui::publish();npc::drawHud();freecam::drawHud();noclip::drawHud();spooner::drawHud();visuals::draw();speedometer::draw();WAIT(0);
    }
}
static void __stdcall jobLoop(void*) { jobs::workerMain();for(;;)WAIT(0); }
extern "C" void zt_init(const Host* api,void* base,uint32_t version,const wchar_t* data) {
    host=*api;gameBase=base;gameVersion=version;storage=data;g_module=GetModuleHandleW(nullptr);
    ui::settings.showLogo=false;ui::settings.snow=false;ui::settings.pricedown=false;ui::settings.newTags=false;
}
extern "C" void zt_command(int kind,int index,int arg,const char* text) { if(commands.size()<64)commands.push_back({kind,index,arg,text?text:""}); }
extern "C" bool zt_hidden() { return ui::hidden(); }
extern "C" bool zt_capture_hidden() { return ui::captureHidden; }
extern "C" void zt_tick() {
    if(stopped||!gameBase)return;
    const DWORD thread=GetCurrentThreadId();if(ownerThread&&ownerThread!=thread)return;ownerThread=thread;
    if(!IsThreadAFiber()){caller=ConvertThreadToFiber(nullptr);if(!caller)return;}else caller=GetCurrentFiber();
    if(!mainFiber)mainFiber=CreateFiber(512*1024,mainLoop,nullptr);if(!jobFiber)jobFiber=CreateFiber(512*1024,jobLoop,nullptr);
    const auto now=GetTickCount64();
    if(mainFiber&&now>=wakeMain){activeFiber=mainFiber;SwitchToFiber(mainFiber);}
    if(jobFiber&&now>=wakeJob){activeFiber=jobFiber;SwitchToFiber(jobFiber);}
    activeFiber=nullptr;caller=nullptr;
}
extern "C" void zt_stop() {
    stopped=true;g_unloaded=true;addons::shutdown();bodyshape::shutdown(false);spooner::shutdown();firstperson::shutdown();
    // Fibers can be suspended inside game task callbacks; retain their stacks
    // until process teardown rather than free a stack still referenced by a task.
}
