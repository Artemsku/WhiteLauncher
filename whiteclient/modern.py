from pathlib import Path
import os,json,zipfile,subprocess
src=Path(__file__).resolve().parent
ver='1.21.1'
root=Path(os.environ['WHITECLIENT_DATA_DIR'])
jdk=Path(os.environ['WHITECLIENT_JDK'])
work=src.parents[1]/'tmp'/('client-'+ver)
work.mkdir(exist_ok=True)
mods=root/'clusters'/(ver+' Fabric')/'mods'
lib=root/'metadata/libraries'
mc=next((root/'.minecraft/.fabric/remappedJars').glob('minecraft-'+ver+'-*/client-intermediary.jar'))
poly=next(mods.glob('polyplus-*.jar'))
cp=os.pathsep.join(map(str,[mc,poly,*[next(lib.rglob(n)) for n in ('asm-9*.jar','asm-tree*.jar','sponge-mixin*.jar','fabric-loader*.jar','authlib-6*.jar','gson-*.jar')],mods/'*',root/'.minecraft/.fabric/processedMods/*']))
for f in src.glob('*.java'):
 s=f.read_text(encoding='utf8')
 for a,b in [('net.minecraft.unmapped.','net.minecraft.'),('net/minecraft/unmapped/','net/minecraft/'),('C_97147141','class_640'),('C_22168528','class_2960'),('C_16311865','class_355'),('C_16953354','class_1076'),('f_63214670','field_5323'),('m_15269411','method_2966'),('new class_2960(','class_2960.method_60655('),('whiteclient-189','whiteclient-1211'),('1.8.9',ver)]:s=s.replace(a,b)
 if f.name=='TabMark.java':
  s=s.replace('draw(int x,int y,class_640 player)','draw(int x,int y,class_640 player,net.minecraft.class_332 ctx)').replace('PolyPlusBadge.drawBadge(ICON,x,y,8,8,128,128);','ctx.method_25290(ICON,x,y,0f,0f,8,8,8,8);')
 if f.name=='UiPlugin.java':
  i=s.index('                if(a.name.equals("m_63541474')
  j=s.index('            if(measure!=before)',i)
  s=s[:i]+'''                if(a.name.equals("method_27525") && a.getPrevious() instanceof VarInsnNode v && v.var==12){
                    var extra=new InsnList();
                    extra.add(new VarInsnNode(ALOAD,11));
                    extra.add(new MethodInsnNode(INVOKESTATIC,"whiteclient/TabMark","width","(ILnet/minecraft/class_640;)I",false));
                    ins.insert(a,extra);measure++;
                }
                if(a.name.equals("method_27535")){
                    var pos=x.getPrevious();
                    while(pos!=null && !(pos instanceof VarInsnNode v && v.var==25 && v.getOpcode()==ILOAD))pos=pos.getPrevious();
                    if(pos==null)continue;
                    var extra=new InsnList();
                    extra.add(new VarInsnNode(ILOAD,26));extra.add(new VarInsnNode(ALOAD,27));extra.add(new VarInsnNode(ALOAD,1));
                    extra.add(new MethodInsnNode(INVOKESTATIC,"whiteclient/TabMark","draw","(IILnet/minecraft/class_640;Lnet/minecraft/class_332;)I",false));
                    ins.insert(pos,extra);draw++;
                }
            }
'''+s[j:]
  s=s.replace('draw!=2','draw!=1')
 (work/f.name).write_text(s,encoding='utf8')
dest=work/'classes';dest.mkdir(exist_ok=True)
with zipfile.ZipFile(src/'whiteclient-1.8.9.jar') as old,zipfile.ZipFile(poly) as pp:
 import re
 targets=set()
 for i in old.namelist():
  if i.startswith('whiteclient/mix/') and i.endswith('.class'):
   targets.update(a.decode() for a in re.findall(rb'(?:org/polyfrost/|androidx/)[a-zA-Z0-9_/$]+',old.read(i).replace(b".",b"/")) if not a.startswith(b'org/polyfrost/polyplus/') or a.decode()+'.class' in pp.namelist())
 targets.update(['net/minecraft/class_355','net/minecraft/class_1076'])
 targets.update('org/codeberg/chromatic/freelook/option/FreelookConfig$'+axis for axis in ('Pitch','Yaw'))
 targets.add('net/minecraft/class_1078')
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
    m=json.loads(data);m['depends'].update(minecraft=ver,polyplus='2.8.0',java='>=21');m['version']='0.5.11+'+ver;data=json.dumps(m)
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
 print(len(targets),targets[:4])
