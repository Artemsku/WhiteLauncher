package whiteclient;

import java.lang.reflect.*;
import java.util.*;
import androidx.compose.ui.text.AnnotatedString;
import java.nio.file.*;

public final class Controls {
    private static final String GUI="org.polyfrost.polyplus.client.gui.";
    private static final Path FILE=Path.of("config","whiteclient-189.properties");
    static volatile boolean ru;
    private static volatile String selected = "en_us";
    private static volatile Properties extra = new Properties();
    private static final Properties words=new Properties();
    static {
        try(var stream=Controls.class.getResourceAsStream("/whiteclient-ru.properties")){
            words.load(new java.io.InputStreamReader(stream,java.nio.charset.StandardCharsets.UTF_8));
        }catch(Exception e){System.err.println("[WhiteClient] "+e);}
    }
    private static volatile Object locale;
    private static Method getLocale,setLocale;
    private static final Properties settings=new Properties();
    static {
        try(var stream=Controls.class.getResourceAsStream("/whiteclient-settings.properties")){
            settings.load(new java.io.InputStreamReader(stream,java.nio.charset.StandardCharsets.UTF_8));
        }catch(Exception e){System.err.println("[WhiteClient] "+e);}
    }
    // Check the final text, including overrides provided by resource packs.
    private static final Map<String,String> nativeStrings = new HashMap<>();
    static {
        for(String name:settings.stringPropertyNames())
            if(name.startsWith("native.")) nativeStrings.put(name.substring(7),settings.getProperty(name));
    }
    public static String correctNative(String value, String key) {
        if(!ru || value==null || !value.equals(nativeStrings.get(key))) return value;
        return settings.getProperty(key,value);
    }
    private static synchronized void initLocale() throws Exception {
        if(locale!=null)return;
        getLocale=method("androidx.compose.runtime.State","getValue",0);
        setLocale=method("androidx.compose.runtime.MutableState","setValue",1);
        Object policy=method("androidx.compose.runtime.SnapshotStateKt","structuralEqualityPolicy",0).invoke(null);
        locale=method("androidx.compose.runtime.SnapshotStateKt","mutableStateOf",2).invoke(null,selected,policy);
    }
    public static void observe() throws Exception {
        if(locale==null)initLocale();
        getLocale.invoke(locale);
    }
    public static AnnotatedString rich(AnnotatedString source){
        if(source==null)return source;
        String old=source.getText(), localized=display(old);
        return old.equals(localized)?source:new AnnotatedString(localized,List.of(),List.of());
    }
    public static String display(String value){
        if(value==null)return null;
        if(value.startsWith("Hitbox: ") && settings.containsKey(value))
            return ru ? settings.getProperty(value) : value.substring("Hitbox: ".length());
        if(value.startsWith("Lobby: ") && settings.containsKey(value))
            return ru ? settings.getProperty(value) : value.substring("Lobby: ".length());
        if(value.startsWith("Screencapper: ") && settings.containsKey(value))
            return ru ? settings.getProperty(value) : value.substring("Screencapper: ".length());
        if(!ru)return extra.getProperty(value,value);
        if(value.endsWith(" embedded") && value.contains(" entries, "))
            return "Записей — "+value.substring(0,value.length()-9).replace(" entries, ",", с векторами — ");
        if(value.startsWith("High-res · "))return "Высокое разрешение · "+value.substring("High-res · ".length());
        if(value.startsWith("Panorama · Six ") && value.endsWith(" faces"))
            return "Панорама · 6 граней по "+value.substring("Panorama · Six ".length(),value.length()-6);
        if(value.startsWith("Timer · Takes it in ") && (value.endsWith(" seconds")||value.endsWith(" second")))
            return "Таймер · Через "+value.substring("Timer · Takes it in ".length(),value.lastIndexOf(' '))+" с";
        if(value.endsWith(" slots, at least 2") && value.contains(" of "))
            return value.replace(" of "," из ").replace(" slots, at least 2"," ячеек, минимум 2");
        String direct=settings.getProperty(value);
        if(direct!=null)return direct;
        return captions.getOrDefault(value,value);

    }
    public static String language(String code){
        String id=code==null?"en_us":code.replace('-', '_').toLowerCase(Locale.ROOT);
        if(selected.equals(id))return code;
        Properties next=new Properties();
        if(Set.of("uk_ua","pl_pl","de_de","es_es").contains(id)){
            try(var stream=Controls.class.getResourceAsStream("/whiteclient-"+id+".properties")){
                next.load(new java.io.InputStreamReader(stream,java.nio.charset.StandardCharsets.UTF_8));
            }catch(Exception e){System.err.println("[WhiteClient] "+e);}
        }
        extra=next;
        selected=id;
        ru="ru_ru".equals(id);
        if(locale!=null)try{setLocale.invoke(locale,selected);}catch(Exception e){System.err.println("[WhiteClient] "+e);}
        System.out.println("[WhiteClient] language="+code);
        return code;
    }
    private static final Map<String,String> captions=new java.util.concurrent.ConcurrentHashMap<>();
    public static String translate(String s){
        if(s==null)return null;
        if(s.equals("Polyfrosted"))return ru?"Матовая":"Frosted";
        if(s.equals("PolyGlass"))return ru?"Стекло":"Glass";
        if(s.startsWith("Show the OneClient logo in inventories"))return ru?"В инвентаре и настройках":"In inventory and settings";
        String english=s.replace("OneClient","WhiteClient").replace("ONECLIENT","WHITECLIENT");
        String translated=words.getProperty(s);
        if(translated!=null && !translated.equals(s))
            captions.putIfAbsent(english,translated.replace("OneClient","WhiteClient").replace("ONECLIENT","WHITECLIENT"));
        return english;
    }
    public static String count(String s){
        if(!ru){
            for(String label:List.of("Clashing","Not bound"))
                if(s.startsWith(label+" ("))return display(label)+s.substring(label.length());
            return s;
        }
        return s.replace("Clashing (","Конфликты (").replace("Not bound (","Не назначено (").replace(" saved"," сохранено").replace("Tour · ","Обучение · ").replace(" of "," из ");
    }
    public static String key(String label){
        if(label==null||label.length()!=1)return label;
        String alphabet="ёйцукенгшщзхъфывапролджэячсмитьбю";
        int i=alphabet.indexOf(Character.toLowerCase(label.charAt(0)));
        return i<0?label:String.valueOf("^QWERTYUIOP[]ASDFGHJKL;'ZXCVBNM,.".charAt(i)).replace('^',(char)96);
    }
    static volatile boolean custom = read();
    private static boolean original=true, white;
    private static Object state,click;
    private static Method page, read, write, mark, offset;
    private static boolean read(){
        try{return !Files.readString(FILE).contains("white=false");}catch(Exception e){return true;}
    }
    private static Method method(String type,String name,int args) throws Exception {
        for(Method m:Class.forName(type).getMethods())if(m.getName().equals(name)&&m.getParameterCount()==args){m.setAccessible(true);return m;}
        for(Method m:Class.forName(type).getDeclaredMethods())if(m.getName().equals(name)&&m.getParameterCount()==args){m.setAccessible(true);return m;}
        throw new NoSuchMethodException(type+"/"+name);
    }
    public static boolean hidden(boolean existing,Enum<?> tab){
        return existing||switch(tab.name()){case "Wardrobe","Marketplace","News","Events"->true;default->false;};
    }
    public static String icon(String src){
        if(!white)return src;
        return src.endsWith("logo.svg")?"assets/polyplus/mainmenu/whiteclient.svg":"assets/whiteclient/text.svg";
    }
    public static float padding(float v){
        return v==140f?(white?345f:135f):(white?100f:310f);
    }
    public static boolean either(boolean enabled){original=enabled; return original||custom;}
    private static Object toggle(Object proxy,Method m,Object[] args)throws Exception{
        if(m.getName().equals("hashCode"))return System.identityHashCode(proxy);
        if(m.getName().equals("equals"))return proxy==args[0];
        if(m.getName().equals("toString"))return "WhiteClient watermark";
        custom=Boolean.TRUE.equals(args[0]);
        write.invoke(state,custom);
        try {Files.writeString(FILE,"white="+custom+"\n");} catch(Exception e){System.err.println("[WhiteClient] "+e);}
        return Class.forName("kotlin.Unit").getField("INSTANCE").get(null);
    }
    public static void choices(boolean enabled,Object callback,Object composer,int flags)throws Exception{
        if(page==null)page=method(GUI+"PolyPlusOnboardingScreenKt","WatermarkPage",4);
        white=false;
        page.invoke(null,enabled,callback,composer,1);
        if(state==null){
            Class<?> fn=Class.forName("kotlin.jvm.functions.Function1");
            click=Proxy.newProxyInstance(fn.getClassLoader(),new Class<?>[]{fn},Controls::toggle);
            read=method("androidx.compose.runtime.State","getValue",0);
            write=method("androidx.compose.runtime.MutableState","setValue",1);
            Object policy=method("androidx.compose.runtime.SnapshotStateKt","structuralEqualityPolicy",0).invoke(null);
            state=method("androidx.compose.runtime.SnapshotStateKt","mutableStateOf",2).invoke(null,custom,policy);
        }
        try {
            white=true;
            page.invoke(null,read.invoke(state),click,composer,1);
        } finally {white=false;}
    }
    public static void draw(Object self,long color,float scale,Object modifier,Object composer,int flags)throws Exception{
        if(mark==null){
            mark=method(GUI+"ClientWatermark","Mark-iPRSM58",5);
            offset=method("androidx.compose.foundation.layout.OffsetKt","offset-VpY3zN4$default",5);
        }
        if(original)mark.invoke(self,color,scale*.65f,modifier,composer,1);
        if(custom)try {
            white=true;
            if(original){
                int pos=(int)method("org.polyfrost.polyplus.client.PolyPlusConfig","getWatermarkPosition",0).invoke(null);
                modifier=offset.invoke(null,modifier,0f,(pos==2||pos==3||pos==5?-17f:17f)*scale,1,null);
            }
            mark.invoke(self,color,scale*.65f,modifier,composer,1);
        }finally{white=false;}
    }
}
