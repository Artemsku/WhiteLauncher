import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Properties;
import whiteclient.Controls;

// java -cp whiteclient-1.21.1.jar tests/NativeTranslationTest.java
class NativeTranslationTest {
    public static void main(String[] args) throws Exception {
        var strings = new Properties();
        try (var stream = Controls.class.getResourceAsStream("/whiteclient-settings.properties")) {
            strings.load(new InputStreamReader(stream, StandardCharsets.UTF_8));
        }
        var original = new HashMap<String, String>();
        for (String name : strings.stringPropertyNames()) {
            if (name.startsWith("native.")) {
                original.put(name.substring("native.".length()), strings.getProperty(name));
            }
        }
        if (original.isEmpty()) throw new AssertionError("Missing native strings");
        var locale=Controls.class.getDeclaredField("ru");
        locale.setAccessible(true);
        for(boolean russian:new boolean[]{false,true,false}){
            locale.setBoolean(null,russian);
            for (var entry:Map.of("Panorama · Six 1024 × 1024 faces","Панорама · 6 граней по 1024 × 1024",
                "Timer · Takes it in 3 seconds","Таймер · Через 3 с","5 of 8 slots, at least 2","5 из 8 ячеек, минимум 2",
                "Hitbox: Toggled","Клавиша","Lobby: Normal","Иногда","Lobby: Home","Дом","Enable ScrollWheel","Прокрутка колёсиком мыши","While streaming","Во время трансляции",
                "Pause on hover","Не скрывать при наведении","Screencapper: Coordinates","Координаты").entrySet()){
                var expected=russian?entry.getValue():entry.getKey().replace("Screencapper: ","").replace("Lobby: ","").replace("Hitbox: ","");
                if(!expected.equals(Controls.display(entry.getKey())))throw new AssertionError(entry);
            }
            for(var entry:Map.of(
                "Lobby (OneClient)", "Лобби (WhiteClient)",
                "Smart (monitor refresh rate + 60)", "Авто (частота монитора + 60)",
                "4659 entries, 3023 embedded", "Записей — 4659, с векторами — 3023",
                "Factor Delay", "Учитывать задержку поднятия щита",
                "nbtac.options.field.ignore_letter_case", "Не учитывать регистр",
                "Initial Zoom", "Начальное приближение",
                "Your skin","Ваш скин",
                "Other accounts","Другие аккаунты",
                "Ease Out Exponential","Плавная остановка (экспонента)",
                "OK Zoomer","OK Zoomer").entrySet()){
                var expected=russian?entry.getValue():entry.getKey();
                if(!expected.equals(Controls.display(entry.getKey())))throw new AssertionError(entry);
            }
            for(String hud:List.of("Saturation","Health HUD","Hotbar HUD","Keystrokes HUD","FPS HUD","Item Counter HUD"))
                if(!hud.equals(Controls.display(hud)))throw new AssertionError(hud);
            original.forEach((key, value) -> {
                var wanted=russian ? strings.getProperty(key) : value;
                if (!wanted.equals(Controls.correctNative(value,key))) throw new AssertionError(key);
                if (!"custom".equals(Controls.correctNative("custom",key))) throw new AssertionError("custom");
                if (Controls.correctNative(null,key)!=null) throw new AssertionError("missing");
                if (!value.equals(Controls.correctNative(value,"other"))) throw new AssertionError("unrelated");
            });
        }
        System.out.println("OK " + original.size());
    }
}
