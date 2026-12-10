package conf;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

import org.spongepowered.configurate.CommentedConfigurationNode;
import org.spongepowered.configurate.hocon.HoconConfigurationLoader;
import org.spongepowered.configurate.objectmapping.ConfigSerializable;
import org.spongepowered.configurate.objectmapping.meta.Comment;
import org.spongepowered.configurate.objectmapping.meta.Setting;

/** Sponge's configurate (object mapping over HOCON), which many server mods use for their config files. */
public class ConfigConformance {
    static void out(Object line) { System.out.println(line); }

    @ConfigSerializable
    public static class Limits {
        public int homes = 3;
        public double cooldown = 1.5;
    }

    @ConfigSerializable
    public static class Settings {
        @Comment("Shown to players on join")
        public String greeting = "Welcome";
        @Setting("max-players")
        public int maxPlayers = 20;
        public boolean enabled = true;
        public List<String> worlds = new ArrayList<>(List.of("overworld", "nether"));
        public Map<String, Integer> costs = new LinkedHashMap<>(Map.of("tp", 5));
        public Limits limits = new Limits();
    }

    public static void run() {
        try {
            out("hocon " + com.typesafe.config.ConfigFactory.parseString("a = 1\nb { c = hi }").getInt("a") + " " + com.typesafe.config.ConfigFactory.parseReader(new java.io.StringReader("x = [1, 2]")).getIntList("x") + " " + HoconConfigurationLoader.builder().buildAndLoadString("q = 5").node("q").getInt() + " " + com.typesafe.config.ConfigFactory.parseString("b { c = hi }").root().render(com.typesafe.config.ConfigRenderOptions.concise()));
            java.lang.reflect.AnnotatedType annotated = io.leangen.geantyref.GenericTypeReflector.annotate(Settings.class);
            out("config annotated " + annotated.getAnnotations().length + " " + annotated.isAnnotationPresent(ConfigSerializable.class) + " " + Settings.class.getAnnotations().length + " " + Settings.class.getAnnotations()[0].annotationType().getSimpleName() + " " + (annotated.getAnnotation(ConfigSerializable.class) != null) + " " + annotated.getType());
            out("config probe " + Settings.class.isAnnotationPresent(ConfigSerializable.class) + " " + (org.spongepowered.configurate.serialize.TypeSerializerCollection.defaults().get(Settings.class) != null) + " " + (org.spongepowered.configurate.serialize.TypeSerializerCollection.defaults().get(String.class) != null) + " " + (org.spongepowered.configurate.serialize.TypeSerializerCollection.defaults().get(Integer.class) != null) + " " + org.spongepowered.configurate.objectmapping.ObjectMapper.factory().get(Settings.class).mappedType());
        } catch (Exception e) {
            out("config probe failed " + e);
        }
        try {
            CommentedConfigurationNode node = HoconConfigurationLoader.builder().build().createNode();
            Settings defaults = new Settings();
            node.set(Settings.class, defaults);
            String written = HoconConfigurationLoader.builder().buildAndSaveString(node);
            out("config written " + written.replace("\n", "|"));
            org.spongepowered.configurate.ConfigurationNode read = HoconConfigurationLoader.builder().buildAndLoadString("greeting = \"Hi there\"\nmax-players = 50\nworlds = [a, b, c]\nlimits { homes = 7 }\n");
            Settings loaded = read.get(Settings.class);
            out("config read " + loaded.greeting + " " + loaded.maxPlayers + " " + loaded.enabled + " " + loaded.worlds + " " + loaded.costs + " " + loaded.limits.homes + " " + loaded.limits.cooldown);
            out("config node " + read.node("limits", "homes").getInt() + " " + read.node("missing").virtual() + " " + read.node("worlds").childrenList().size() + " " + read.node("greeting").getString());
        } catch (Exception e) {
            out("config failed " + e);
        }
    }
}
