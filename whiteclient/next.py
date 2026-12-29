from pathlib import Path
import os,json,zipfile,subprocess
src=Path(__file__).resolve().parent
import sys
ver=sys.argv[1]
named=ver.startswith("26.")
root=Path(os.environ['WHITECLIENT_DATA_DIR'])
jdk=Path(os.environ['WHITECLIENT_JDK'])
work=src.parents[1]/'tmp'/('client-'+ver)
work.mkdir(exist_ok=True)
mods=root/'clusters'/'1.21.1 Fabric'/'mods'
lib=root/'metadata/libraries'
mc=next(mods.glob('polyplus-*.jar'))
poly=src.parents[1]/'tmp/modern'/(ver+'.jar')
cp=os.pathsep.join(map(str,[mc,*[next(lib.rglob(n)) for n in ('asm-9*.jar','asm-tree*.jar','sponge-mixin*.jar','fabric-loader*.jar','authlib-6*.jar','gson-*.jar')],mods/'*',root/'.minecraft/.fabric/processedMods/*']))
for f in src.glob('*.java'):
 s=f.read_text(encoding='utf8')
 for a,b in [('net.minecraft.unmapped.','net.minecraft.'),('net/minecraft/unmapped/','net/minecraft/'),('C_97147141','class_640'),('C_22168528','class_2960'),('C_16311865','class_355'),('C_16953354','class_1076'),('f_63214670','field_5323'),('m_15269411','method_2966'),('new class_2960(','class_2960.method_60655('),('whiteclient-189','whiteclient-'+ver),('1.8.9',ver)]:s=s.replace(a,b)
 if f.name=='TabMark.java':
  s=s[:s.index('    private static final C_') if '    private static final C_' in s else s.index('    private static final class_')]+s[s.index('    // The account'):s.index('    private static boolean mine')]+"""
    public static boolean mine;
    public static Object icon;
    public static boolean select(boolean enabled,java.util.UUID id,String name){
        beginFrame();
        var local=ClientPlatform.INSTANCE;
        mine=(id!=null && id.equals(local.localPlayerUuid())) ||
            (name!=null && name.equalsIgnoreCase(local.localPlayerName()));
        return mine ? Controls.custom : enabled;
    }
    public static Object texture(Object original){return mine && icon!=null ? icon : original;}
}
"""
  s='\n'.join(l for l in s.splitlines() if not l.startswith('import net.minecraft.'))
 if f.name=='UiPlugin.java':
  s=s[:s.index('    private static void tabMark')]+s[s.index('    private static void profileAction'):]
  s=s[:s.index('    private static void ownBadge')]+(src/'native-tab.java.txt').read_text(encoding='utf8')+s[s.index('    public void preApply'):]
  s=s.replace('if(cn.equals("class_355")){tabMark(n);return;}','')
  if named:s=s.replace('class_1076','LanguageManager').replace('field_5323','currentCode')
 (work/f.name).write_text(s,encoding='utf8')
dest=work/'classes';dest.mkdir(exist_ok=True)
with zipfile.ZipFile(src/'whiteclient-1.8.9.jar') as old,zipfile.ZipFile(poly) as pp:
 import re
 targets=set()
 for i in old.namelist():
  if i.startswith('whiteclient/mix/') and i.endswith('.class'):
   targets.update(a.decode() for a in re.findall(rb'(?:org/polyfrost/|androidx/)[a-zA-Z0-9_/$]+',old.read(i).replace(b".",b"/")) if not a.startswith(b'org/polyfrost/polyplus/') or a.decode()+'.class' in pp.namelist())
 targets.add('net/minecraft/client/resources/language/LanguageManager' if named else 'net/minecraft/class_1076')
 targets.update('org/codeberg/chromatic/freelook/option/FreelookConfig$'+axis for axis in ('Pitch','Yaw'))
 targets.add('net/minecraft/client/resources/language/ClientLanguage' if named else 'net/minecraft/class_1078')
 targets.add('org/polyfrost/polyweather/client/PolyWeatherConfig')
 targets.add('com/lootbeams/compat/oneconfig/LootBeamsOneConfig')
 targets.add('dev/microcontrollers/rendertweaks/config/RenderTweaksConfig')
 targets.add('dev/deftu/screencapper/config/ScreencapperConfig')
 targets.add('org/polyfrost/redaction/client/RedactionConfig')
 targets.add('org/polyfrost/polyhitbox/config/ModConfig')
 targets.add('net/irisshaders/iris/gui/element/ShaderPackSelectionList')
 targets.add('fr/madu59/obe/client/config/configscreen/OptimisedBlockEntitiesConfigScreen')
 targets=sorted(targets)
 assert len(targets)>70
 (work/'Targets.java').write_text('package whiteclient.mix; import org.spongepowered.asm.mixin.*;\n'+''.join('@Pseudo @Mixin(priority='+('1800' if x.endswith('class_355') else '1000')+',targets="'+x.replace('/','.')+'",remap=false) abstract class Screen%d {}\n'%i for i,x in enumerate(targets)))
 subprocess.run([jdk/'javac.exe','-proc:none','-encoding','UTF-8','--release','21','-cp',cp,'-d',dest,*work.glob('*.java')],check=True)
 with zipfile.ZipFile(work/'modern.jar','w',zipfile.ZIP_DEFLATED) as z:
  for i in old.namelist():
   if i.endswith('.class') or i.endswith('.lang'):continue
   data=old.read(i)
   if i=='fabric.mod.json':
    m=json.loads(data);m['depends'].update(minecraft=ver,polyplus='2.8.0',java='>=21');m['version']='0.6.0+'+ver;data=json.dumps(m)
   if i=='whiteclient.mixins.json':
    m=json.loads(data);m['client']=['Screen%d'%j for j in range(len(targets))];data=json.dumps(m)
   import modern_ru
   if i=='whiteclient-settings.properties':data=modern_ru.settings(data)
   z.writestr(i,data)
  modern_ru.resources(z)
  for f in dest.rglob('*.class'):
   if f.stem.startswith('Screen') and int(f.stem[6:])>=len(targets):continue
   z.write(f,f.relative_to(dest).as_posix())
 (src/('whiteclient-'+ver+'.jar')).write_bytes((work/'modern.jar').read_bytes())
 print(ver,len(targets),flush=True)
