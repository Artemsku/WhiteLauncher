package whiteclient;

import com.mojang.authlib.GameProfile;
import net.minecraft.unmapped.C_22168528;
import net.minecraft.unmapped.C_97147141;
import org.polyfrost.polyplus.client.PolyPlusBadge;
import org.polyfrost.polyplus.client.utils.ClientPlatform;

public final class TabMark {
    private static final C_22168528 ICON = new C_22168528("whiteclient","icon.png");
    private static final int ADVANCE=10;
    // The account can finish connecting after the world has loaded.
    // Ask PolyPlus to reconcile its existing visible set, never subscribe by nickname.
    private static long nextCheck,nextReport;
    private static boolean sample,failed;
    private static int rows,matched;
    private static java.lang.reflect.Method refresh;
    public static void beginFrame(){
        sample=false;
        long now=System.nanoTime();
        if(failed || (nextCheck!=0 && now-nextCheck<0)) return;
        nextCheck=now+3_000_000_000L;
        try {
            if(!org.polyfrost.polyplus.client.PolyPlusConfig.getShowPolyPlusIndicator()
                || !org.polyfrost.polyplus.privacy.PrivacyConsent.allowsOnlineServices()
                || !org.polyfrost.polyplus.client.network.websocket.PolyConnection.INSTANCE.isConnected()) return;
            var sync=org.polyfrost.polyplus.client.cosmetics.CosmeticSync.INSTANCE;
            if(refresh==null) refresh=sync.getClass().getMethod("refreshVisibleSubscriptions-d1pmJ48");
            Object result=refresh.invoke(sync);
            if(result!=null && result.getClass().getName().equals("kotlin.Result$Failure"))
                System.err.println("[WhiteClient] Tab refresh failed");
            if(nextReport==0 || now-nextReport>=0) {
                sample=true;rows=matched=0;nextReport=now+15_000_000_000L;
            }
        } catch(ReflectiveOperationException | LinkageError | RuntimeException e){
            failed=!(e instanceof java.lang.reflect.InvocationTargetException);
            System.err.println("[WhiteClient] Tab refresh: "+e.getClass().getSimpleName());
        }
    }
    public static void endFrame(){
        if(sample) System.out.println("[WhiteClient] Tab: other rows="+rows+", confirmed badges="+matched);
        sample=false;
    }
    private static boolean mine(C_97147141 entry) {
        return Controls.custom && localEntry(entry);
    }
    public static boolean localEntry(C_97147141 entry) {
        if (entry==null) return false;
        GameProfile profile=entry.m_15269411();
        if (profile==null) return false;
        var local=ClientPlatform.INSTANCE;
        return (profile.getId()!=null && profile.getId().equals(local.localPlayerUuid()))
            || (profile.getName()!=null && profile.getName().equalsIgnoreCase(local.localPlayerName()));
    }
    public static int width(int width,C_97147141 player) {
        if(sample && player!=null && !localEntry(player)){rows++;if(PolyPlusBadge.shouldBadgeTab(player))matched++;}
        return mine(player) ? width+ADVANCE : width;
    }
    public static int draw(int x,int y,C_97147141 player) {
        if(!mine(player)) return x;
        PolyPlusBadge.drawBadge(ICON,x,y,8,8,128,128);
        return x+ADVANCE;
    }
}

