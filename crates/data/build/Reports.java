import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Collection;
import net.minecraft.SharedConstants;
import net.minecraft.core.DefaultedRegistry;
import net.minecraft.core.MappedRegistry;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.server.Bootstrap;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.Property;

/**
 * The two datagen reports Calcite's build reads, registries.json and blocks.json, in the format of the game's own
 * RegistryDumpReport and BlockListReport. Only used for modded builds: there it runs on the converted game with the
 * mods loaded (calcite-modrun extract), so the reports list the mods' entries after vanilla's, with the ids a Fabric
 * client gives them.
 */
public class Reports {
    public static void main(String[] args) throws IOException {
        SharedConstants.tryDetectVersion();
        Bootstrap.bootStrap();
        freeze();
        write(Path.of(args[0]), registries());
        write(Path.of(args[1]), blocks());
        write(Path.of(args[2]), modItemComponents());
    }

    /**
     * The default components of the mods' items, by item id, as the game's RegistryComponentsReport writes them
     * (a DataComponentPatch through registry ops over JSON). Vanilla's items come from vanilla's own report. Built
     * with the built-in registries only: an item whose components need a data-driven registry is written as null.
     */
    static String modItemComponents() {
        net.minecraft.core.HolderLookup.Provider lookup = lenientLookup();
        com.mojang.serialization.DynamicOps<com.google.gson.JsonElement> ops = lookup.createSerializationContext(com.mojang.serialization.JsonOps.INSTANCE);
        java.util.Map<Identifier, net.minecraft.core.component.DataComponentMap> built = new java.util.HashMap<>();
        boolean[] initialized = {false};
        StringBuilder out = new StringBuilder("{");
        boolean first = true;
        for (net.minecraft.world.item.Item item : BuiltInRegistries.ITEM) {
            Identifier key = BuiltInRegistries.ITEM.getKey(item);
            if (key.getNamespace().equals("minecraft")) {
                continue;
            }
            String json;
            try {
                net.minecraft.core.component.DataComponentMap components;
                try {
                    components = item.components();
                } catch (RuntimeException unbound) {
                    // Components are bound as the world's registries load; build them the way that does.
                    if (!initialized[0]) {
                        initialized[0] = true;
                        for (var pending : BuiltInRegistries.DATA_COMPONENT_INITIALIZERS.build(lookup)) {
                            if (pending.key().equals(net.minecraft.core.registries.Registries.ITEM)) {
                                pending.forEach((holder, map) -> built.put(holder.key().identifier(), map));
                            }
                        }
                    }
                    components = built.get(key);
                    if (components == null) {
                        throw unbound;
                    }
                }
                net.minecraft.core.component.DataComponentPatch patch = net.minecraft.core.component.DataComponentPatch.builder().set(components).build();
                json = net.minecraft.core.component.DataComponentPatch.CODEC.encodeStart(ops, patch).getOrThrow().toString();
            } catch (RuntimeException failure) {
                System.err.println("Reports: the components of " + key + " could not be written: " + failure);
                json = "null";
            }
            if (!first) {
                out.append(',');
            }
            first = false;
            out.append('"').append(key).append("\":").append(json);
        }
        return out.append('}').toString();
    }

    /**
     * What the game's bootstrap does once every registry is filled: bind each entry's value, so it can be read. The
     * converted game fills only the registries its world uses, so a registry that cannot be frozen is left out of
     * the report (the build then keeps vanilla's entries for it).
     */
    static void freeze() {
        BuiltInRegistries.REGISTRY.freeze();
        for (Registry<?> registry : BuiltInRegistries.REGISTRY) {
            try {
                if (registry instanceof MappedRegistry<?> mapped) {
                    mapped.bindAllTagsToEmpty();
                }
                registry.freeze();
            } catch (RuntimeException failure) {
                System.err.println("Reports: " + registry.key().identifier() + " could not be frozen: " + failure.getMessage());
            }
        }
    }

    /**
     * The built-in registries, plus a stand-in for each data-driven one (damage types, enchantments, ...), which
     * the converted game does not load: it answers any entry with a stand-alone holder and any tag as empty, so
     * component initializers that refer to them (fire resistance's damage type tag, say) can run, and the
     * references encode as their ids, as in the game's own report.
     */
    static net.minecraft.core.HolderLookup.Provider lenientLookup() {
        net.minecraft.core.RegistryAccess.Frozen builtIn = net.minecraft.core.RegistryAccess.fromRegistryOfRegistries(BuiltInRegistries.REGISTRY);
        java.util.Map<net.minecraft.resources.ResourceKey<?>, StandIn<?>> standIns = new java.util.HashMap<>();
        return new net.minecraft.core.HolderLookup.Provider() {
            @Override
            public java.util.stream.Stream<net.minecraft.resources.ResourceKey<? extends Registry<?>>> listRegistryKeys() {
                return builtIn.listRegistryKeys();
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> java.util.Optional<? extends net.minecraft.core.HolderLookup.RegistryLookup<T>> lookup(net.minecraft.resources.ResourceKey<? extends Registry<? extends T>> key) {
                java.util.Optional<? extends net.minecraft.core.HolderLookup.RegistryLookup<T>> found = builtIn.lookup(key);
                if (found.isPresent()) {
                    return found;
                }
                return java.util.Optional.of((StandIn<T>) standIns.computeIfAbsent(key, StandIn::new));
            }
        };
    }

    static final class StandIn<T> implements net.minecraft.core.HolderLookup.RegistryLookup<T> {
        final net.minecraft.resources.ResourceKey<? extends Registry<? extends T>> registry;

        @SuppressWarnings("unchecked")
        StandIn(net.minecraft.resources.ResourceKey<?> registry) {
            this.registry = (net.minecraft.resources.ResourceKey<? extends Registry<? extends T>>) registry;
        }

        @Override
        public net.minecraft.resources.ResourceKey<? extends Registry<? extends T>> key() {
            return registry;
        }

        @Override
        public com.mojang.serialization.Lifecycle registryLifecycle() {
            return com.mojang.serialization.Lifecycle.stable();
        }

        @Override
        public java.util.stream.Stream<net.minecraft.core.Holder.Reference<T>> listElements() {
            return java.util.stream.Stream.empty();
        }

        @Override
        public java.util.stream.Stream<net.minecraft.core.HolderSet.Named<T>> listTags() {
            return java.util.stream.Stream.empty();
        }

        @Override
        public java.util.Optional<net.minecraft.core.Holder.Reference<T>> get(net.minecraft.resources.ResourceKey<T> key) {
            return java.util.Optional.of(net.minecraft.core.Holder.Reference.createStandAlone(this, key));
        }

        @Override
        public java.util.Optional<net.minecraft.core.HolderSet.Named<T>> get(net.minecraft.tags.TagKey<T> tag) {
            return java.util.Optional.of(net.minecraft.core.HolderSet.emptyNamed(this, tag));
        }
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    static String registries() {
        StringBuilder out = new StringBuilder("{");
        boolean firstRegistry = true;
        for (Registry<?> each : BuiltInRegistries.REGISTRY) {
            @SuppressWarnings({"rawtypes", "unchecked"})
            Registry<Object> registry = (Registry) each;
            if (registry.keySet().stream().anyMatch(key -> !registry.get(key).map(holder -> holder.isBound()).orElse(false))) {
                continue;
            }
            if (!firstRegistry) {
                out.append(',');
            }
            firstRegistry = false;
            out.append('"').append(registry.key().identifier()).append("\":{");
            if (registry instanceof DefaultedRegistry<?> defaulted) {
                out.append("\"default\":\"").append(defaulted.getDefaultKey()).append("\",");
            }
            out.append("\"entries\":{");
            boolean firstEntry = true;
            for (Identifier key : registry.keySet()) {
                if (!firstEntry) {
                    out.append(',');
                }
                firstEntry = false;
                out.append('"').append(key).append("\":{\"protocol_id\":").append(registry.getId(registry.getValue(key))).append('}');
            }
            out.append("},\"protocol_id\":").append(((Registry) BuiltInRegistries.REGISTRY).getId(each)).append('}');
        }
        return out.append('}').toString();
    }

    static String blocks() {
        StringBuilder out = new StringBuilder("{");
        boolean firstBlock = true;
        for (Block block : BuiltInRegistries.BLOCK) {
            if (!firstBlock) {
                out.append(',');
            }
            firstBlock = false;
            out.append('"').append(BuiltInRegistries.BLOCK.getKey(block)).append("\":{");
            Collection<Property<?>> properties = block.getStateDefinition().getProperties();
            if (!properties.isEmpty()) {
                out.append("\"properties\":{");
                boolean firstProperty = true;
                for (Property<?> property : properties) {
                    if (!firstProperty) {
                        out.append(',');
                    }
                    firstProperty = false;
                    out.append('"').append(property.getName()).append("\":[");
                    boolean firstValue = true;
                    for (Object value : property.getPossibleValues()) {
                        if (!firstValue) {
                            out.append(',');
                        }
                        firstValue = false;
                        out.append('"').append(name(property, value)).append('"');
                    }
                    out.append(']');
                }
                out.append("},");
            }
            out.append("\"states\":[");
            boolean firstState = true;
            for (BlockState state : block.getStateDefinition().getPossibleStates()) {
                if (!firstState) {
                    out.append(',');
                }
                firstState = false;
                out.append("{\"id\":").append(Block.getId(state));
                if (state == block.defaultBlockState()) {
                    out.append(",\"default\":true");
                }
                if (!properties.isEmpty()) {
                    out.append(",\"properties\":{");
                    boolean firstValue = true;
                    for (Property<?> property : properties) {
                        if (!firstValue) {
                            out.append(',');
                        }
                        firstValue = false;
                        out.append('"').append(property.getName()).append("\":\"").append(name(property, state.getValue(property))).append('"');
                    }
                    out.append('}');
                }
                out.append('}');
            }
            out.append("]}");
        }
        return out.append('}').toString();
    }

    @SuppressWarnings("unchecked")
    static <T extends Comparable<T>> String name(Property<T> property, Object value) {
        return property.getName((T) value);
    }

    static void write(Path path, String text) throws IOException {
        try (BufferedWriter out = Files.newBufferedWriter(path, StandardCharsets.UTF_8)) {
            out.write(text);
        }
    }
}
