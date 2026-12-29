import whiteclient.Controls;
import java.util.List;

public class LanguageTest {
    static void check(String code, String play, String settings) {
        if (!code.equals(Controls.language(code))) throw new AssertionError(code);
        if (!play.equals(Controls.display("Play")) || !settings.equals(Controls.display("Settings")))
            throw new AssertionError(code + " " + Controls.display("Play") + " " + Controls.display("Settings"));
        for (String text : List.of("FPS HUD", "Keystrokes HUD", "Armor Status", "Ping", "Shaders", "Custom Text", "F1", "Esc", "W"))
            if (!text.equals(Controls.display(text))) throw new AssertionError(text);
    }

    public static void main(String[] args) {
        check("en_US", "Play", "Settings");
        check("uk_UA", "Грати", "Налаштування");
        check("pl_pl", "Graj", "Ustawienia");
        check("de_DE", "Spielen", "Einstellungen");
        check("es_es", "Jugar", "Ajustes");
        check("en_us", "Play", "Settings");
        check("xx_XX", "Play", "Settings");
        check("de-DE", "Spielen", "Einstellungen");
        Controls.language("ru_ru");
        if (!"Играть".equals(Controls.display(Controls.translate("Play")))) throw new AssertionError("ru");
        check("en_US", "Play", "Settings");
    }
}
