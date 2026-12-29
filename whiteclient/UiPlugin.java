package whiteclient;

import java.util.*;
import java.io.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.*;
import static org.objectweb.asm.Opcodes.*;
import org.spongepowered.asm.mixin.extensibility.*;

public final class UiPlugin implements IMixinConfigPlugin {
    private static final String HOOK = "whiteclient/Controls";
    private static final Properties ru = new Properties();
    private static boolean russian;
    public void onLoad(String pkg) {
        try(var in=UiPlugin.class.getResourceAsStream("/whiteclient-ru.properties")){
            ru.load(new InputStreamReader(in, StandardCharsets.UTF_8));
            russian=Files.readAllLines(Path.of("options.txt")).stream().anyMatch(x->x.toLowerCase(Locale.ROOT).startsWith("lang:ru_"));
            System.out.println("[WhiteClient] 1.8.9 • "+ru.size()+" strings, Russian="+russian);
        } catch(Exception e){System.err.println("[WhiteClient] "+e);}
    }
    public String getRefMapperConfig(){return null;}
    public boolean shouldApplyMixin(String t,String m){return true;}
    public void acceptTargets(Set<String> mine,Set<String> others){}
    public List<String> getMixins(){return null;}
    public void postApply(String t,ClassNode n,String m,IMixinInfo i){}
    static MethodInsnNode call(String name,String desc){return new MethodInsnNode(INVOKESTATIC,HOOK,name,desc,false);}
    static final String STR="(Ljava/lang/String;)Ljava/lang/String;";
    static final Set<String> keys=Set.of("Space","Esc","Backspace","Tab","Enter","Caps Lock","Shift","Ctrl","Win","Alt","Menu","PrtSc","ScrLk","Pause","Ins","Home","PgUp","Del","End","PgDn","Up","Left","Down","Right","Num","Left click","Right click","Middle click","Back button","Forward button");
    static void captions(List<AnnotationNode> annotations){
        if(annotations==null)return;
        for(var a:annotations){
            if(!a.desc.contains("/config/v1/annotations/")||a.values==null)continue;
            for(int i=0;i<a.values.size();i+=2){
                if(!Set.of("title","description","subcategory","category").contains(a.values.get(i)))continue;
                if(!(a.values.get(i+1) instanceof String text))continue;
                if(text.equals("OneClient Watermark")||text.startsWith("Show the OneClient logo in inventories"))continue;
                String brand=text.startsWith("Send your in-game FPS")?"the Polyfrost service":"WhiteClient";
                a.values.set(i+1,text.replace("OneClient",brand).replace("connection to PolyPlus","connection to the Polyfrost service"));
            }
        }
    }
    private static void empty(MethodNode m) {
        m.instructions.clear();
        m.tryCatchBlocks.clear();
        if(m.localVariables!=null)m.localVariables.clear();
        m.instructions.add(new InsnNode(RETURN));
    }
    private static void removeCosmeticsConfig(ClassNode n) {
        // Keep the static accessors used by the renderer, without a OneConfig tree.
        for(String name:List.of("addToInitQueue","preload")){
            MethodNode noOp=new MethodNode(ACC_PUBLIC,name,"()V",null,null);
            empty(noOp); noOp.maxLocals=1;
            n.methods.add(noOp);
        }
        for(var m:n.methods)if(m.name.equals("<clinit>")){
            for(var x:m.instructions.toArray()){
                if(x instanceof FieldInsnNode f && f.owner.endsWith("/CosmeticVisibility") && f.name.equals("EVERYONE"))
                    f.name="NOBODY";
                if(x instanceof MethodInsnNode a && a.name.equals("preload")){
                    var start=x.getPrevious();
                    while(m.instructions.getLast()!=start)m.instructions.remove(m.instructions.getLast());
                    m.instructions.set(start,new InsnNode(RETURN));
                    if(m.localVariables!=null)m.localVariables.clear();
                    return;
                }
            }
        }
        throw new IllegalStateException("Unsupported cosmetics initializer");
    }
    private static void removePage(ClassNode n){
        for(var m:n.methods){
            var ins=m.instructions;
            if(m.name.equals("openCosmetics")||m.name.equals("openCosmeticsFromKeybind"))empty(m);
            if(m.name.equals("register")){
                // Drop the standalone wardrobe registration as well.
                for(var x:ins.toArray())if(x instanceof FieldInsnNode f && f.name.equals("oneClientPages")){
                    for(var a:ins.toArray()){
                        if(a==x)break;
                        if(a.getOpcode()>=0)ins.remove(a);
                    }
                    break;
                }
            }
            if(!m.name.equals("<clinit>"))continue;
            for(var x:ins.toArray())if(x instanceof TypeInsnNode a && a.getOpcode()==ANEWARRAY && a.desc.endsWith("$OneClientPageSpec")){
                var size=x.getPrevious();
                if(!(size instanceof IntInsnNode count)||count.operand!=7)throw new IllegalStateException("Page count");
                count.operand=6;
                int index=0;
                for(var y=x.getNext();y!=null && index<7;){
                    var next=y.getNext();
                    if(y instanceof TypeInsnNode row && row.getOpcode()==NEW && row.desc.equals(a.desc)){
                        var slot=y.getPrevious();
                        while(slot.getOpcode()<0)slot=slot.getPrevious();
                        if(index<6?slot.getOpcode()!=ICONST_0+index:slot.getOpcode()!=BIPUSH)throw new IllegalStateException("Page index");
                        if(index==1){
                            var end=y;
                            while(end.getOpcode()!=AASTORE)end=end.getNext();
                            next=end.getNext();
                            if(!(((LdcInsnNode)y.getNext().getNext()).cst.equals("cosmetics")))throw new IllegalStateException("Page order");
                            var array=slot.getPrevious();
                            while(array.getOpcode()<0)array=array.getPrevious();
                            if(array.getOpcode()!=ALOAD)throw new IllegalStateException("Page array");
                            for(var z=array;z!=next;){var after=z.getNext();if(z.getOpcode()>=0)ins.remove(z);z=after;}
                        } else if(index>1)ins.set(slot,new InsnNode(ICONST_0+index-1));
                        index++;
                    }
                    y=next;
                }
                if(index!=7)throw new IllegalStateException("Missing page");
                System.out.println("[WhiteClient] Removed cosmetics page registration");
                break;
            }
        }
    }
    private static void tabMark(ClassNode n){
        // Only change the name draw coordinates. Score/ping coordinates stay intact.
        int measure=0,draw=0;
        for(var m:n.methods){
            int before=measure;
            var ins=m.instructions;
            for(var x:ins.toArray()){
                if(!(x instanceof MethodInsnNode a))continue;
                if(a.name.equals("m_63541474") && a.getNext() instanceof MethodInsnNode width && width.name.equals("m_09235706")){
                    var extra=new InsnList();
                    extra.add(new VarInsnNode(ALOAD,9));
                    extra.add(new MethodInsnNode(INVOKESTATIC,"whiteclient/TabMark","width","(ILnet/minecraft/unmapped/C_97147141;)I",false));
                    ins.insert(width,extra);measure++;
                }
                if(a.name.equals("m_27673420")){
                    var pos=x.getPrevious();
                    for(int i=0;i<4;i++)pos=pos.getPrevious();
                    if(!(pos instanceof VarInsnNode v)||v.var!=22||v.getOpcode()!=ILOAD)continue;
                    var extra=new InsnList();
                    extra.add(new VarInsnNode(ILOAD,23));extra.add(new VarInsnNode(ALOAD,24));
                    extra.add(new MethodInsnNode(INVOKESTATIC,"whiteclient/TabMark","draw","(IILnet/minecraft/unmapped/C_97147141;)I",false));
                    ins.insert(pos,extra);draw++;
                }
            }
            if(measure!=before) {
                ins.insert(new MethodInsnNode(INVOKESTATIC,"whiteclient/TabMark","beginFrame","()V",false));
                for(var end:ins.toArray()) if(end.getOpcode()==RETURN)
                    ins.insertBefore(end,new MethodInsnNode(INVOKESTATIC,"whiteclient/TabMark","endFrame","()V",false));
            }
        }
        System.out.println("[WhiteClient] Tab layout "+measure+" / "+draw);
        if(measure!=1||draw!=2)throw new IllegalStateException("Unexpected 1.8.9 tab layout");
    }
    private static void profileAction(MethodNode m){
        var ins=m.instructions;
        for(var x:ins.toArray())if(x instanceof LdcInsnNode l && "oneconfig.profiles.menu.export_zip".equals(l.cst)){
            var init=x.getNext();
            while(!(init instanceof MethodInsnNode c && c.name.equals("<init>") && c.owner.endsWith("/MenuAction")))init=init.getNext();
            var ctor=(MethodInsnNode)init;
            var extra=new InsnList();
            extra.add(new VarInsnNode(ALOAD,10));
            extra.add(new TypeInsnNode(NEW,ctor.owner));
            extra.add(new InsnNode(DUP));
            extra.add(new MethodInsnNode(INVOKESTATIC,"whiteclient/Share","label","()Ljava/lang/String;",false));
            extra.add(new VarInsnNode(ALOAD,2));
            extra.add(new MethodInsnNode(INVOKEVIRTUAL,"org/polyfrost/oneconfig/internal/ui/screens/UiProfile","getId","()Ljava/lang/String;",false));
            extra.add(new MethodInsnNode(INVOKESTATIC,"whiteclient/Share","action","(Ljava/lang/String;)Lkotlin/jvm/functions/Function0;",false));
            extra.add(new LdcInsnNode("upload"));
            for(int i=0;i<3;i++)extra.add(new InsnNode(ACONST_NULL));
            extra.add(new VarInsnNode(ILOAD,1));extra.add(new InsnNode(ICONST_1));extra.add(new InsnNode(IXOR));
            for(int i=0;i<7;i++)extra.add(new InsnNode(ACONST_NULL));
            extra.add(new InsnNode(ICONST_0));extra.add(new InsnNode(ICONST_0));
            extra.add(new InsnNode(LCONST_0));extra.add(new LdcInsnNode(131000));extra.add(new InsnNode(ACONST_NULL));
            extra.add(new MethodInsnNode(INVOKESPECIAL,ctor.owner,ctor.name,ctor.desc,false));
            extra.add(new MethodInsnNode(INVOKEINTERFACE,"java/util/List","add","(Ljava/lang/Object;)Z",true));
            extra.add(new InsnNode(POP));
            ins.insert(init.getNext().getNext(),extra);
            return;
        }
    }
    private static void removeConnections(MethodNode m){
        for(var x:m.instructions.toArray())if(x instanceof LdcInsnNode l && "Connected".equals(l.cst)){
            var end=x.getNext();
            while(end!=null && !(end instanceof MethodInsnNode a && a.name.equals("PanelSection")))end=end.getNext();
            if(end==null) continue;
            for(var y=x;y!=end;){var next=y.getNext();if(y.getOpcode()>=0)m.instructions.remove(y);y=next;}
            m.instructions.remove(end);
        }
    }
    private static void clientFeatures(String cn,ClassNode n){
        for(var m:n.methods){
            if(cn.equals("ProfilesKt")){
                if(m.name.equals("ProfileCard$menuEntries"))profileAction(m);
                for(var x:m.instructions.toArray())
                    if(x instanceof MethodInsnNode a && a.name.equals("translated") && a.desc.endsWith(")Ljava/lang/String;"))
                        m.instructions.insert(x,call("display",STR));
            }
            if(cn.equals("AccountSwitcherKt")){
                if(m.name.startsWith("AccountsHome"))removeConnections(m);
                if(m.name.equals("ConnectedRows")||m.name.equals("DiscordRow"))empty(m);
            }
            boolean calendar=cn.equals("EventsRepository"),discord=cn.equals("DiscordLink");
            if((calendar&&Set.of("refresh","claim","sync","getEnabled","readyCount").contains(m.name))
                || (discord&&Set.of("available","refresh","startLink","setJoinServer","unlink","windowFocused").contains(m.name))
                || (cn.equals("EventEntryKt")&&Set.of("EventTagPill","EventDockTile","EventDockGlyph").contains(m.name))
                || (cn.equals("EventsPageKt")&&m.name.equals("EventsPage"))){
                if(m.desc.endsWith(")V"))empty(m);
                if(m.desc.endsWith(")Z")||m.desc.endsWith(")I")){
                    empty(m);m.instructions.clear();m.instructions.add(new InsnNode(ICONST_0));m.instructions.add(new InsnNode(IRETURN));
                }
            }
        }
    }
    // Skip only the setup question. Leave consent records and service permission checks intact.
    private static void skipServiceQuestion(ClassNode n) {
        for(var m:n.methods) for(var x:m.instructions.toArray()) {
            if(x instanceof MethodInsnNode a && a.owner.equals("org/polyfrost/polyplus/privacy/PrivacyConsent")
                && a.name.equals("needsPrompt") && a.desc.equals("()Z") && a.getOpcode()==INVOKEVIRTUAL) {
                m.instructions.insertBefore(x,new InsnNode(POP));
                m.instructions.set(x,new InsnNode(ICONST_0));
            }
        }
    }

    private static void capeCards(ClassNode n) {
        String config="dev/deftu/bettercloaks/config/BetterCloaksConfig";
        for(var m:n.methods) {
            String id=m.name+m.desc;
            boolean available=id.equals("getWaveyCapesAvailable()Z");
            boolean read=id.equals("currentWaveyCapes()Ljava/lang/Boolean;");
            if(!available && !read && !id.equals("applyWaveyCapes(Z)Z"))continue;
            empty(m);
            var ins=m.instructions;
            ins.clear();
            m.visibleLocalVariableAnnotations=null;
            m.invisibleLocalVariableAnnotations=null;
            m.maxStack=2;
            if(available) {
                String loader="net/fabricmc/loader/api/FabricLoader";
                ins.add(new MethodInsnNode(INVOKESTATIC,loader,"getInstance","()L"+loader+";",true));
                ins.add(new LdcInsnNode("bettercloaks"));
                ins.add(new MethodInsnNode(INVOKEINTERFACE,loader,"isModLoaded","(Ljava/lang/String;)Z",true));
            } else {
                ins.add(new FieldInsnNode(GETSTATIC,config,"INSTANCE","L"+config+";"));
                if(read) {
                    ins.add(new MethodInsnNode(INVOKEVIRTUAL,config,"getEnabled","()Z",false));
                    ins.add(new MethodInsnNode(INVOKESTATIC,"java/lang/Boolean","valueOf","(Z)Ljava/lang/Boolean;",false));
                } else {
                    ins.add(new VarInsnNode(ILOAD,1));
                    ins.add(new MethodInsnNode(INVOKEVIRTUAL,config,"setEnabled","(Z)V",false));
                    ins.add(new InsnNode(ICONST_1));
                }
            }
            ins.add(new InsnNode(read?ARETURN:IRETURN));
        }
    }

    // Keep the native preference, UUID/proxy lookup and drawing for other players.
    // Replace the debug shortcut with an early rejection for our own WhiteClient row.
    private static void ownBadge(ClassNode n) {
        for(var m:n.methods) if(m.name.equals("shouldBadgeTab")) {
            for(var x:m.instructions.toArray()) if(x instanceof FieldInsnNode f
                && f.getOpcode()==GETSTATIC && f.owner.equals(n.name) && f.name.equals("DEBUG_FORCE")) {
                var branch=f.getNext();
                while(branch!=null && branch.getOpcode()<0) branch=branch.getNext();
                if(branch==null || branch.getOpcode()!=IFEQ || branch.getNext().getOpcode()!=ICONST_1
                    || branch.getNext().getNext().getOpcode()!=IRETURN)
                    throw new IllegalStateException("Unexpected PolyPlus Tab branch");
                m.instructions.insertBefore(f,new VarInsnNode(ALOAD,0));
                m.instructions.set(f,new MethodInsnNode(INVOKESTATIC,"whiteclient/TabMark","localEntry","(Lnet/minecraft/unmapped/C_97147141;)Z",false));
                m.instructions.set(branch.getNext(),new InsnNode(ICONST_0));
                return;
            }
        }
        throw new IllegalStateException("Missing PolyPlus Tab check");
    }
    public void preApply(String t,ClassNode n,String mixin,IMixinInfo info){
        if(t.equals("net.minecraft.class_1078") || t.equals("net.minecraft.client.resources.language.ClientLanguage")){
            for(var method:n.methods){
                if((method.access & ACC_STATIC)!=0 || !method.desc.equals("(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;"))continue;
                if(!method.name.equals("method_4679") && !method.name.equals("getOrDefault"))continue;
                for(var ins:method.instructions.toArray()){
                    if(ins.getOpcode()!=ARETURN)continue;
                    var before=new InsnList();
                    before.add(new VarInsnNode(ALOAD,1));
                    before.add(call("correctNative","(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;"));
                    method.instructions.insertBefore(ins,before);
                }
                method.maxStack++;
                System.out.println("[WhiteClient] client language lookup installed");
                return;
            }
            return;
        }
        if(t.equals("net.irisshaders.iris.gui.element.ShaderPackSelectionList")
                || t.equals("fr.madu59.obe.client.config.configscreen.OptimisedBlockEntitiesConfigScreen")){
            for(var method:n.methods)for(var ins:method.instructions.toArray())
                if(ins instanceof LdcInsnNode literal && ("Download Shaders".equals(literal.cst)
                        || "Obe configuration screen".equals(literal.cst)))
                    method.instructions.insert(ins,call("display",STR));
            return;
        }
        if(t.equals("org.polyfrost.polyhitbox.config.ModConfig")){
            // Only qualify the radio button captions, not the option IDs or HUD text.
            for(var method:n.methods)for(var ins:method.instructions.toArray())
                if(ins instanceof LdcInsnNode literal && literal.cst instanceof String label
                        && ins.getNext()!=null && ins.getNext().getOpcode()==AASTORE)
                    switch(label){
                        case "Toggled","Hovered","Held" -> literal.cst="Hitbox: "+label;
                    }
            return;
        }
        if(t.equals("org.polyfrost.polyplus.client.PolyPlusLobbyConfig")){
            // The dropdown stores an index. Qualify captions only, then keep the usual branding pass.
            for(var field:n.fields)if(field.visibleAnnotations!=null)
                for(var annotation:field.visibleAnnotations)if(annotation.values!=null)
                    for(int i=0;i+1<annotation.values.size();i+=2)
                        if("options".equals(annotation.values.get(i)) && annotation.values.get(i+1) instanceof List<?> list){
                            var options=new ArrayList<Object>(list);
                            options.replaceAll(v -> v instanceof String label ? switch(label){
                                case "Wave", "Focus pull", "First light", "Match theme", "Real time", "Day", "Sunset", "Night", "Reduced", "Aurora", "Home", "Cave", "Nether", "The End", "Minecraft music", "12-hour", "24-hour", "Often", "Rarely", "Full", "Normal" -> "Lobby: "+label;
                                default -> label;
                            } : v);
                            annotation.values.set(i+1,options);
                        }
        }
        if(t.equals("org.polyfrost.redaction.client.RedactionConfig")){
            for(var field:n.fields)if(field.name.equals("slotNumberPosition") && field.visibleAnnotations!=null)
                for(var annotation:field.visibleAnnotations)if(annotation.values!=null)
                    for(int i=0;i+1<annotation.values.size();i+=2)
                        if("title".equals(annotation.values.get(i)) && "Position".equals(annotation.values.get(i+1)))
                            annotation.values.set(i+1,"Label position");
            for(var method:n.methods)for(var ins:method.instructions.toArray())
                if(ins instanceof LdcInsnNode literal && "Position".equals(literal.cst))literal.cst="Label position";
            return;
        }
        if(t.equals("dev.deftu.screencapper.config.ScreencapperConfig")){
            // Keep ambiguous labels separate from HUD names. Never rewrite storage keys.
            for(var method:n.methods)for(var ins:method.instructions.toArray())
                if(ins instanceof LdcInsnNode literal && literal.cst instanceof String label)
                    switch(label){
                        case "Coordinates","Position","Dimension","Biome","Actions","Flash","View","Upload" ->
                            literal.cst="Screencapper: "+label;
                    }
            return;
        }
        if(t.equals("dev.microcontrollers.rendertweaks.config.RenderTweaksConfig")){
            // Saturation is also the name of a HUD. Only qualify this config's labels.
            for(var method:n.methods)for(var ins:method.instructions.toArray())
                if(ins instanceof LdcInsnNode literal && "Saturation".equals(literal.cst))literal.cst="Color saturation";
            return;
        }
        if(t.equals("com.lootbeams.compat.oneconfig.LootBeamsOneConfig")){
            // The preset is stored as an index. Scope captions to this dropdown only.
            for(var field:n.fields)if(field.name.equals("presetIndex") && field.visibleAnnotations!=null)
                for(var annotation:field.visibleAnnotations)if(annotation.values!=null){
                    var values=annotation.values;
                    for(int i=0;i+1<values.size();i+=2)
                        if("options".equals(values.get(i)) && values.get(i+1) instanceof List<?> list &&
                           list.equals(List.of("Custom","Classic","Borderlands","Minimalist","Performance")))
                            values.set(i+1,List.of("Custom preset","Classic preset","Borderlands preset","Minimalist preset","Performance preset"));
                }
            return;
        }
        if(t.equals("org.polyfrost.polyweather.client.PolyWeatherConfig")){
            // Only the weather dropdown uses Clear in the sense of clear skies.
            for(var field:n.fields)if(field.visibleAnnotations!=null)
                for(var annotation:field.visibleAnnotations)if(annotation.values!=null)
                    for(Object value:annotation.values)if(value instanceof java.util.List<?> list &&
                            list.contains("Rain") && list.contains("Storm") && list.contains("Clear")){
                        java.util.Collections.replaceAll(annotation.values,value,
                            list.stream().map(v->"Clear".equals(v)?"Clear skies":v).toList());
                        return;
                    }
            return;
        }
        // Disambiguate camera axes from audio pitch and tool names in the shared dictionary.
        if(t.startsWith("org.codeberg.chromatic.freelook.option.FreelookConfig$")){
            if(n.visibleAnnotations!=null) for(var annotation:n.visibleAnnotations){
                var values=annotation.values;
                if(values==null)continue;
                for(int k=0;k+1<values.size();k+=2){
                    if("subcategory".equals(values.get(k)) && "Axes".equals(values.get(k+1)))
                        values.set(k+1,"Camera axes");
                    if("title".equals(values.get(k))){
                        if("Pitch".equals(values.get(k+1)))values.set(k+1,"Camera pitch");
                        if("Yaw".equals(values.get(k+1)))values.set(k+1,"Camera yaw");
                    }
                }
            }
            return;
        }
        String cn=t.substring(t.lastIndexOf('.')+1);
        if(cn.equals("PolyPlusBadge")){ownBadge(n);return;}
        if(cn.equals("OnboardingFeatures")){capeCards(n);return;}
        if(cn.equals("PolyPlusOnboardingScreenKt")||cn.equals("LobbyOnboardingKt"))skipServiceQuestion(n);
        if(cn.equals("PolyPlusCosmeticsConfig")){removeCosmeticsConfig(n);return;}
        if(cn.equals("PolyPlusOneConfigIntegration"))removePage(n);
        if(cn.equals("C_16311865")){tabMark(n);return;}
        clientFeatures(cn,n);
        if(cn.equals("ProfilesKt")||cn.equals("DiscordLink")||cn.equals("EventsRepository")||cn.equals("EventEntryKt")||cn.equals("EventsPageKt"))return;
        boolean onboarding=cn.equals("PolyPlusOnboardingScreenKt"), chrome=cn.equals("LobbyChromeKt"), hud=cn.equals("ClientWatermark");
        if(cn.startsWith("PolyPlus")&&cn.endsWith("Config")){
            if(n.visibleAnnotations!=null)for(var a:n.visibleAnnotations){
                if(!a.desc.equals("Lkotlin/Metadata;"))continue;
                for(int i=0;i<a.values.size();i+=2)if(a.values.get(i).equals("d2") && a.values.get(i+1) instanceof List<?> list){
                    var copy=new ArrayList<Object>(list);
                    copy.replaceAll(v->v instanceof String text && text.contains("OneClient") && text.contains(" ") && !text.contains("Watermark") && !text.contains("OneClient logo") ? text.replace("OneClient",text.startsWith("Send your in-game FPS")?"the Polyfrost service":"WhiteClient"):v);
                    a.values.set(i+1,copy);
                }
            }
            for(var f:n.fields){captions(f.visibleAnnotations);captions(f.invisibleAnnotations);}
            for(var m:n.methods){captions(m.visibleAnnotations);captions(m.invisibleAnnotations);}
            return;
        }
        for(MethodNode m:n.methods){
            if(m.instructions.size()==0)continue;
            var ins=m.instructions;
            if(cn.equals("StartupArt")){
                for(var x:ins.toArray()){
                    if(x instanceof LdcInsnNode l && "polyplus".equals(l.cst))l.cst="whiteclient";
                    if(x instanceof InvokeDynamicInsnNode concat)
                        for(int j=0;j<concat.bsmArgs.length;j++)
                            if(concat.bsmArgs[j] instanceof String path && path.startsWith("/assets/polyplus/startup/"))
                                concat.bsmArgs[j]=path.replace("/assets/polyplus/","/assets/whiteclient/");
                }
                continue;
            }
            boolean text=t.equals("androidx.compose.foundation.text.BasicTextKt");
            boolean plain=text && m.name.startsWith("BasicText") && m.desc.startsWith("(Ljava/lang/String;");
            boolean styled=text && m.name.startsWith("BasicText") && m.desc.startsWith("(Landroidx/compose/ui/text/AnnotatedString;");
            boolean inText=false;
            boolean page=onboarding&&m.name.equals("WatermarkPage");
            boolean discord=false;
            for(var x:ins.toArray()){
                if(cn.equals("PolyPlusMainMenuScreenKt") && x instanceof MethodInsnNode call
                    && call.owner.endsWith("/PolyPlusMainMenuConfig") && call.name.equals("getHideMainMenuCosmetics")
                    && call.desc.equals("()Z") && call.getOpcode()==INVOKESTATIC){
                    // Take the built-in no-wardrobe branch including its Compose spacing.
                    ins.set(x,new InsnNode(ICONST_1));
                    continue;
                }
                if(plain||styled){
                    if(x instanceof MethodInsnNode scope && scope.name.equals("startRestartGroup"))inText=true;
                    if(x instanceof MethodInsnNode scope && scope.name.equals("endRestartGroup"))inText=false;
                    if(inText && x instanceof VarInsnNode v && v.var==0 && v.getOpcode()==ALOAD)
                        ins.insert(x,styled?call("rich","(Landroidx/compose/ui/text/AnnotatedString;)Landroidx/compose/ui/text/AnnotatedString;"):call("display",STR));
                }
                if(x instanceof MethodInsnNode group && group.name.equals("startRestartGroup") &&
                    (plain || styled || cn.equals("ConfigScreenKt") || t.contains(".gui."))){
                    ins.insert(group,call("observe","()V"));
                }
                if(text||cn.equals("ConfigScreenKt"))continue;
                if(cn.equals("C_16953354")){
                    if(x instanceof FieldInsnNode field && field.getOpcode()==PUTFIELD && field.name.equals("f_63214670"))ins.insertBefore(x,call("language",STR));
                    continue;
                }
                if(cn.equals("KeymapKt") && x instanceof MethodInsnNode key && key.name.equals("keyLabel") && key.desc.endsWith(")Ljava/lang/String;"))ins.insert(x,call("key",STR));
                if((n.access&ACC_ENUM)!=0 && m.name.startsWith("get") && m.desc.equals("()Ljava/lang/String;") && x.getOpcode()==ARETURN)ins.insertBefore(x,call("translate",STR));
                if(onboarding && m.name.equals("ScreenRow") && x instanceof LdcInsnNode f && Float.valueOf(92f).equals(f.cst)){f.cst=120f;continue;}
                if(x instanceof LdcInsnNode l && l.cst instanceof String s){
                    // The translated group name otherwise overrides the branded fallback.
                    if(cn.equals("PolyPlusOneConfigIntegration") && s.equals("polyplus.pagegroup.oneclient")
                        && l.getNext() instanceof LdcInsnNode label && "OneClient".equals(label.cst)
                        && label.getNext() instanceof MethodInsnNode factory
                        && factory.owner.endsWith("/PageText$Companion") && factory.name.equals("translatable")
                        && factory.desc.startsWith("(Ljava/lang/String;Ljava/lang/String;)")) {
                        ins.remove(l);
                        label.cst="WhiteClient";
                        factory.name="literal";
                        factory.desc=factory.desc.replace("Ljava/lang/String;Ljava/lang/String;","Ljava/lang/String;");
                        continue;
                    }
                    if(onboarding && s.equals("Wavey Capes")){l.cst="Better Cloaks";continue;}
                    if(s.equals("OneClient") && (n.access&ACC_ENUM)==0){l.cst="WhiteClient";continue;}
                    if(cn.equals("C_88528069")&&!s.equals("Super Secret Settings..."))continue;
                    if(cn.equals("KeymapKt") && keys.contains(s))continue;
                    if(cn.equals("PolyPlusOneConfigIntegration")&&s.equals("assets/polyplus/brand/oneclient.svg")){
                        l.cst="assets/whiteclient/text.svg";continue;
                    }
                    if(chrome&&s.equals("Join our Discord"))discord=true;
                    if(page && (s.endsWith("/logo.svg")||s.endsWith("/oneclient.svg")) || hud && m.name.startsWith("Mark-") && s.endsWith("/logo.svg") || hud && s.endsWith("/oneclient.svg")){
                        ins.insert(l,call("icon","(Ljava/lang/String;)Ljava/lang/String;")); continue;
                    }
                    if((chrome||cn.equals("MenuChromeKt"))&&(s.equals("logo")||s.equals("footer-logo"))){l.cst="whiteclient";continue;}
                    if(onboarding&&s.equals("assets/polyplus/mainmenu/logo.svg")){l.cst="assets/polyplus/mainmenu/whiteclient.svg";continue;}
                    if(m.name.equals("<clinit>") && ((n.access&ACC_ENUM)!=0 || s.matches("[A-Z_]{2,}")&&!s.equals("ONECLIENT")))continue;
                    if(cn.equals("OneClientWindowTitle") && m.name.equals("launcherVersion"))continue;
                    if(!s.contains(".kt:")&&!s.contains("http")&&!s.startsWith("assets/")){
                        if(ru.containsKey(s)||s.equals("PolyGlass")||s.equals("Polyfrosted")||s.startsWith("Show the OneClient logo in inventories"))ins.insert(x,call("translate",STR));
                        else if(!s.contains("org.")&&!s.contains("OneClientSettings"))l.cst=s.replace("OneClient ","WhiteClient ").replace(" OneClient"," WhiteClient").replace("ONECLIENT","WHITECLIENT");
                    }
                } else if (x instanceof InvokeDynamicInsnNode d && d.bsm.getOwner().equals("java/lang/invoke/StringConcatFactory")){
                    for(int j=0;j<d.bsmArgs.length;j++)if(d.bsmArgs[j] instanceof String s){
                        if(cn.equals("OneClientWindowTitle"))d.bsmArgs[j]=s.replace("OneClient","WhiteClient");
                        else if(chrome&&s.equals("\u0001   PolyPlus \u0001")){
                            Type[] args=Type.getArgumentTypes(d.desc);
                            if(args.length==2){
                                ins.insertBefore(d,new InsnNode(args[1].getSize()==2?POP2:POP));
                                d.desc=Type.getMethodDescriptor(Type.getReturnType(d.desc),args[0]);
                                d.bsmArgs[j]="\u0001";
                            }
                        }else if(s.contains("OneClient ")||s.contains(" OneClient"))d.bsmArgs[j]=s.replace("OneClient","WhiteClient");
                        else if(s.startsWith("Clashing (")||s.startsWith("Not bound (")||s.endsWith(" saved")||s.startsWith("Tour · "))ins.insert(x,call("count",STR));
                    }
                } else if(page && x instanceof LdcInsnNode l && l.cst instanceof Float f && (f==140f||f==103f)){
                    ins.insert(l,call("padding","(F)F"));
                } else if(page && x instanceof IntInsnNode v && v.operand==24){v.operand=6;}
                else if(cn.equals("LobbyPage")&&m.name.equals("getHidden")&&x.getOpcode()==IRETURN){
                    ins.insertBefore(x,new VarInsnNode(ALOAD,0));
                    ins.insertBefore(x,call("hidden","(ZLjava/lang/Enum;)Z")); m.maxStack+=1;
                } else if(x instanceof MethodInsnNode a){
                    if(discord&&a.name.startsWith("NavIconButton-")){
                        Type[] args=Type.getArgumentTypes(a.desc);
                        for(int k=args.length-1;k>=0;k--)ins.insertBefore(x,new InsnNode(args[k].getSize()==2?POP2:POP));
                        ins.remove(x); discord=false;
                    }else if(cn.equals("FeaturedServers")&&a.name.equals("getSponsoredServers")&&a.desc.equals("()Z")){
                        ins.set(x,new InsnNode(ICONST_0));
                    }else if(onboarding&&a.name.equals("WatermarkPage")&&!m.name.startsWith("WatermarkPage")){
                        ins.set(x,call("choices","(ZLjava/lang/Object;Ljava/lang/Object;I)V"));
                    }else if(hud&&a.name.equals("getWatermarkEnabled")){
                        ins.insert(x,call("either","(Z)Z"));
                    }else if(hud&&m.name.equals("Content")&&a.name.startsWith("Mark-")){
                        ins.set(x,call("draw","(Ljava/lang/Object;JFLjava/lang/Object;Ljava/lang/Object;I)V"));
                    }
                }
            }
        }
        if(chrome||onboarding||hud)System.out.println("[WhiteClient] UI: "+cn);
    }
}




