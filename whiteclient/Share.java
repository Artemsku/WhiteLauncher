package whiteclient;

import com.google.gson.*;
import java.io.*;
import java.nio.file.*;
import java.time.*;
import java.time.format.DateTimeFormatter;
import java.util.*;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.regex.Pattern;
import java.util.zip.*;
import kotlin.Unit;
import kotlin.jvm.functions.Function0;
import org.polyfrost.oneconfig.api.config.v1.ConfigManager;

public final class Share {
    private static final AtomicBoolean busy = new AtomicBoolean();
    private static final Set<String> files = Set.of(("behindyouv3 bettergamma-1.8.9 betternightvision betterscreens " +
        "colorsaturation confirmdisconnect countdown custom-block-highlight damagetint droppeditemtweaksv2 " +
        "fovchanger freelook glintcolorizer helditemtweaks mountopacity numericalenchantments " +
        "overflowanimations-1.8.9 overflowparticles overlaytweaks polyblur polycrosshair polyhitbox " +
        "polyplus-screens polyplus-pause polysprint polytime polyweather polyzoom-keybinds rendertweaksv2 " +
        "scrolltweaks shaketweaks smoothscrollingrefurbished smoothskies soundtweaks zoomify").split(" "));
    private static final Pattern privateKey=Pattern.compile("(?i).*(token|password|secret|account|username|uuid|webhook|address|serverIp|apiKey|session|chatMessage|macro|command|email|filepath|directory).*");
    private static final Pattern value=Pattern.compile("(?:#[0-9a-fA-F]{3,8}|[A-Z_0-9-]{1,28}|key\\.(keyboard|mouse)\\.[a-z0-9.]+|org\\.polyfrost\\.[\\w.]+|[a-zA-Z]{0,20})");
    private static boolean safe(JsonElement element,int depth){
        if(depth>32)return false;
        if(element.isJsonObject()){
            for(var item:element.getAsJsonObject().entrySet())
                if(privateKey.matcher(item.getKey()).matches() || !safe(item.getValue(),depth+1)){
                    if(depth!=0 || !Set.of("normal_image","friendly_image","enemy_image").contains(item.getKey())
                        || !item.getValue().isJsonPrimitive()) return false;
                    String png=item.getValue().getAsString();
                    if(png.length()>131072 || !png.startsWith("iVBORw0KGgo") || !png.matches("[A-Za-z0-9+/=]+"))return false;
                }
        }else if(element.isJsonArray()){
            for(var v:element.getAsJsonArray())if(!safe(v,depth+1))return false;
        }else if(element.isJsonPrimitive()&&element.getAsJsonPrimitive().isString())
            return value.matcher(element.getAsString()).matches();
        return true;
    }
    static int filter(Path source,Path target)throws IOException{
        int count=0;
        try(var in=new ZipFile(source.toFile());var out=new ZipOutputStream(Files.newOutputStream(target))){
            for(String file:files){
                String name=file+".json";
                ZipEntry entry=in.getEntry(name);
                if(entry==null||entry.getSize()>2_097_152)continue;
                try(var stream=in.getInputStream(entry)){
                    byte[] data=stream.readNBytes(2_097_153);
                    if(data.length>2_097_152)continue;
                    var obj=JsonParser.parseString(new String(data,java.nio.charset.StandardCharsets.UTF_8));
                    if(!obj.isJsonObject()||!safe(obj,0))continue;
                    out.putNextEntry(new ZipEntry(name));
                    out.write(obj.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));
                    out.closeEntry();count++;
                }catch(JsonParseException ignored){}
            }
        }
        if(count==0)throw new IOException("No portable settings");
        return count;
    }
    public static String label(){return Controls.ru?"Поделиться настройками…":"Share settings…";}
    public static Function0<Unit> action(String id){
        return ()->{
            if(busy.compareAndSet(false,true))Thread.ofPlatform().daemon().name("WhiteClient profile export").start(()->{
                Path raw=null,stage=null;
                try{
                    Path dir=Path.of(System.getProperty("user.home"),"Downloads","WhiteClient");
                    Files.createDirectories(dir);
                    raw=Files.createTempFile("wc-profile-", ".zip");
                    ConfigManager.exportProfile(id,raw);
                    stage=Files.createTempFile(dir,".export-", ".tmp");
                    int n=filter(raw,stage);
                    String stamp=LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd-HHmmss-SSS"));
                    Path result=Files.move(stage,dir.resolve("WhiteClient-"+stamp+".zip"));
                    System.out.println("[WhiteClient] Shared profile prepared: "+n+" files");
                    new ProcessBuilder("explorer.exe","/select,",result.toString()).start();
                }catch(Exception e){
                    System.err.println("[WhiteClient] Profile export: "+e);
                    if(!java.awt.GraphicsEnvironment.isHeadless())javax.swing.SwingUtilities.invokeLater(()->
                        javax.swing.JOptionPane.showMessageDialog(null,Controls.ru?"Не удалось подготовить профиль. Проверьте папку Загрузки/WhiteClient.":"Could not prepare profile. Check Downloads/WhiteClient.","WhiteClient",0));
                }finally{
                    for(Path f:new Path[]{raw,stage})if(f!=null)try{Files.deleteIfExists(f);}catch(IOException ignored){}
                    busy.set(false);
                }
            });
            return Unit.INSTANCE;
        };
    }
}