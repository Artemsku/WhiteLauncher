from scan import *
import subprocess,os
src=Path(__file__).parent
pp=zipfile.ZipFile(p)
mods=c/'mods'
lib=g.parent/'metadata/libraries'
jdk=Path(os.environ['WHITECLIENT_JDK']) if os.environ.get('WHITECLIENT_JDK') else next((g.parent/'metadata/java').rglob('javac.exe')).parent
cp=os.pathsep.join(str(next(lib.rglob(n))) for n in ('asm-9*.jar','asm-tree*.jar','sponge-mixin*.jar','fabric-loader*.jar'))
cp+=os.pathsep+str(g/'.fabric/processedMods/*')
dest=work/'compiled'
dest.mkdir(exist_ok=True)
target=work/'whiteclient-1.8.9.jar'
data=json.loads((work/'screen.json').read_text(encoding='utf8'))
mapping=dict(json.loads(l) for l in (src/'text.jsonl').read_text(encoding='utf8').splitlines())
mapping={k:v for k,v in mapping.items() if not re.search('coroutine|not been initialized|cannot be cast|^Poly|Exception|^OneClient$|^OneConfig$|^Fabric$|^Minecraft$|^OptiFine$|^Forge$|^Hypixel$|^Lunar|^Badlion|^Discord$|^Java$|^Mojang$|^FPS$|^UUID$|^JSON$|^HTTP|^[A-Z][a-z]+[A-Z]|^null|^Unknown host',k) and v and len(v)<len(k)*4+15}
mapping.update(dict(l.split('=',1) for l in (src/'ui.txt').read_text(encoding='utf8').splitlines() if '=' in l))
extras=['gui/PolyPlusMainMenuScreenKt','OneClientWindowTitle','gui/ClientWatermark','gui/lobbyshell/LobbyPage','gui/lobbyshell/MenuChromeKt','gui/MenuWidgetsKt','featured/FeaturedServers']
targets={'org/polyfrost/polyplus/client/'+x for x in extras}
for k,v in data.items():
 if '/gui/' in k and '$' not in k and (k.endswith('Kt') or k.endswith(('LobbyTour','LobbyShell','UiStyleOption','LobbyIcons','LobbyI18n'))) and any(t in mapping for t in v):
  targets.add(k)
targets.update(['org/polyfrost/polyplus/client/gui/ScreenPart','net/minecraft/unmapped/C_88528069'])
targets.add('net/minecraft/unmapped/C_16953354')
targets.update('org/polyfrost/polyplus/client/gui/screens/settings/'+x for x in ('KeyBindSearch','KeyBindSort','SettingsCategory','KeymapKt','InputSettingsPagesKt','KeyBindsSectionKt'))
base='org/polyfrost/polyplus/client/'
targets.update(base+n for n in ('features/BadMods','features/JvmAdvisor','features/StartupTimeNotice','gui/PolyPlusOneConfigIntegration','gui/screens/settings/SettingsOwner','gui/screens/settings/OneClientSettingsPages'))
targets.update(n[:-6] for n in pp.namelist() if n.startswith(base+'PolyPlus') and n.endswith('Config.class') and b'OneClient' in pp.read(n))
targets.update(k for k,v in data.items() if '/gui/' in k and k.endswith('Kt') and any('OneClient' in t for t in v))
targets.update(['androidx/compose/foundation/text/BasicTextKt','org/polyfrost/oneconfig/internal/ui/screens/ConfigScreenKt'])
targets.add(base+'lobby/StartupArt')
targets.update({base+'PolyPlusCosmeticsConfig','net/minecraft/unmapped/C_16311865'})
cp+=os.pathsep+os.pathsep.join(map(str,[p,next((g/'.fabric/remappedJars').glob('minecraft-1.8.9-*/client-intermediary.jar')),next(lib.rglob('authlib-*.jar'))]))
targets.update(base+n for n in ('gui/AccountSwitcherKt','events/EventsRepository','social/DiscordLink','gui/events/EventEntryKt','gui/events/EventsPageKt'))
targets.add('org/polyfrost/oneconfig/internal/ui/screens/ProfilesKt')
cp+=os.pathsep+str(next(lib.rglob('gson-*.jar')))
targets.update(base+n for n in ('PolyPlusBadge','features/OnboardingFeatures','gui/lobbyshell/LobbyOnboardingKt','gui/PolyPlusOnboardingScreenKt'))
targets=sorted(targets)
gen=work/'Targets.java'
gen.write_text('package whiteclient.mix; import org.spongepowered.asm.mixin.*;\n'+''.join('@Pseudo @Mixin(priority='+("1800" if x.endswith("C_16311865") else "1000")+',targets="'+x.replace('/','.')+'",remap=false) abstract class Screen%d {}\n'%i for i,x in enumerate(targets)))
subprocess.run([jdk/'javac.exe','-proc:none','-encoding','UTF-8','--release','21','-cp',cp,'-d',dest,gen,*src.glob('*.java')],check=True)
out=zipfile.ZipFile(target,'w',zipfile.ZIP_DEFLATED)
def save(name,v):
 out.writestr(name,json.dumps(v,ensure_ascii=False) if isinstance(v,dict) else v)
save('fabric.mod.json',dict(schemaVersion=1,id='whiteclient',name='WhiteClient',version='0.5.11+1.8.9',environment='client',icon='assets/whiteclient/icon.png',mixins=['whiteclient.mixins.json'],depends=dict(minecraft='1.8.9',polyplus=['2.7.13','>=2.8.0 <2.9.0'],java='>=25')))
save('whiteclient.mixins.json',dict(required=True,package='whiteclient.mix',plugin='whiteclient.UiPlugin',compatibilityLevel='JAVA_21',client=['Screen%d'%i for i in range(len(targets))]))
for f in dest.rglob('*.class'):
 if f.stem.startswith('Screen') and int(f.stem[6:])>=len(targets):continue
 out.write(f,f.relative_to(dest).as_posix())
save('whiteclient-ru.properties','\n'.join(''.join('\\'+i if i in ' =:#!\\' else i for i in k).replace('\n','\\n')+'='+v.replace('\\','\\\\') for k,v in mapping.items()))
van=zipfile.ZipFile(next((g/'.fabric/remappedJars').glob('minecraft-1.8.9-*/client-intermediary.jar')))
def options(raw):
 return dict(l.split('=',1) for l in raw.decode('utf8').splitlines() if l.startswith(('options.','gui.','controls.','soundCategory.','resourcePack.')) and '=' in l)
en=options(van.read('assets/minecraft/lang/en_US.lang'))
local=next((g.parent/'metadata/assets/objects/df').glob('dfb80*'),None)
translations=json.loads((src/'mod-options-ru.json').read_text(encoding='utf8'))
if local:
 for k,v in options(local.read_bytes()).items():
  if k in en and '%' not in en[k] and len(en[k])>3:
   translations[en[k]]=v
translations.update(json.loads((src/'settings.json').read_text(encoding='utf8')))
translations.update(json.loads((src/'mods-ru.json').read_text(encoding='utf8')))
translations.update(json.loads((src/'reviewed-ru.json').read_text(encoding='utf8')))
# Preserve HUD names even when they coincide with ordinary settings labels.
for name in 'HUD|HUD Elements|Armor Status|Biome|Block Above|C Counter|Combo|CPS|Custom Image|Custom Text|Day|Entity Counter|Facing|FPS|In Game Time|Inventory|Item Counter|Item Tracker|Item Lore|Memory|Ping|Block Place Count|Play Time|Player Head|Player Preview|Pop Combo|Position|Reach|Resource Pack|Saturation|Server Address|Shaders|Social Media Stats|Speed|TPS|Weather|Battery|Clock|Digital Clock|Direction|Keystrokes|Lyrics|Media Player|Mouse Strokes|Potion Effects|Shape|Action Bar|Air|Armor|Boss Bar|Closed Captioning|Experience Bar|Experience Level|Health|Held Item Tooltip|Hotbar|Hunger|Scoreboard|Subtitle|Tab List|Title|Party Member|Height limit'.split('|'):
 translations[name]=name
save('whiteclient-settings.properties','\n'.join(''.join('\\'+i if i in ' =:#!\\' else i for i in k).replace('\n','\\n')+'='+v.replace('\\','\\\\') for k,v in translations.items()))
# Only the startup overlay uses these local WhiteLauncher assets.
from PIL import Image,ImageFont,ImageDraw
from io import BytesIO
logos=work/'marks'
logos.mkdir(exist_ok=True)
(logos/'Mark.java').write_bytes((src/'Mark.java.source').read_bytes())
subprocess.run([jdk/'java.exe',logos/'Mark.java',logos],check=True)
face=zipfile.ZipFile(next(mods.glob('polycompose*.jar'))).read('assets/polycompose/fonts/inter/Inter-Bold.ttf')
for edge,filename in [(64,'64x64.png'),(128,'128x128.png'),(256,'128x128@2x.png')]:
 raw=(logos/f'{edge}.png').read_bytes()
 assert Image.open(BytesIO(raw)).size==(edge,edge)
 save(f'assets/whiteclient/startup/mark_{edge}.png',raw)
pixel=BytesIO();Image.new('RGBA',(1,1),'white').save(pixel,'PNG');save('assets/whiteclient/startup/pixel.png',pixel.getvalue())
for w,h in [(289,54),(577,108),(1154,216)]:
 f=ImageFont.truetype(BytesIO(face),int(w/7.1))
 im=Image.new('RGBA',(w,h),(255,255,255,0))
 canvas=ImageDraw.Draw(im)
 x,y,right,bottom=canvas.textbbox((0,0),'WHITECLIENT',font=f)
 assert right-x<=w
 canvas.text(((w-right-x)//2,(h-bottom-y)//2),'WHITECLIENT',font=f,fill='white')
 outbuf=BytesIO();im.save(outbuf,'PNG');save(f'assets/whiteclient/startup/word_{h}.png',outbuf.getvalue())
save('assets/whiteclient/icon.png',(logos/'128.png').read_bytes())
save('assets/polyplus/mainmenu/whiteclient.svg',(src/'mark.svg').read_bytes())
save('assets/whiteclient/text.svg',(src/'text.svg').read_bytes())
save('assets/minecraft/lang/ru_RU.lang','options.realmsNotifications=Уведомления Realms\n')
lang=json.loads(pp.read('assets/polyplus/lang/en_us.json'))
strings=json.loads((src/'polyplus-ru.json').read_bytes())
vals=[strings[k] for k in lang]
assert len(lang)==len(vals)
save('assets/polyplus/lang/ru_ru.json',dict(zip(lang,vals)))
save('assets/whiteclient/lang/ru_RU.lang','\n'.join(k+'='+v for k,v in zip(lang,vals)))
for code in ('uk_UA','pl_PL','de_DE','es_ES'):
 catalog=json.loads((src/'lang'/(code+'.json')).read_bytes())
 ui=catalog['ui']
 for key,value in catalog['polyplus'].items():
  assert key in lang and lang[key].count('%s')==value.count('%s')
  ui[lang[key].replace('OneClient','WhiteClient')]=value
 save('whiteclient-'+code.lower()+'.properties','\n'.join(''.join('\\'+i if i in ' =:#!\\' else i for i in k)+'='+v.replace('\\','\\\\') for k,v in ui.items()))
 save('assets/polyplus/lang/'+code.lower()+'.json',catalog['polyplus'])
 save('assets/whiteclient/lang/'+code+'.lang','\n'.join(k+'='+v for k,v in catalog['polyplus'].items()))
out.close()
# Cargo includes the last complete JAR in the launcher executable.
with zipfile.ZipFile(target) as built:
 if built.testzip() is not None:
  raise ValueError('Invalid WhiteClient archive')
embedded=src/target.name
pending=embedded.with_suffix('.jar.new')
pending.write_bytes(target.read_bytes())
pending.replace(embedded)
print('Built',target,len(targets),'screens',len(mapping),'localized labels')


