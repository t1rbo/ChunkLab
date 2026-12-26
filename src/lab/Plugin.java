package lab;

import java.util.Map;
import net.minecraftforge.fml.relauncher.IFMLLoadingPlugin;

@IFMLLoadingPlugin.Name("ChunkLab")
@IFMLLoadingPlugin.MCVersion("1.12.2")
@IFMLLoadingPlugin.SortingIndex(1100)
@IFMLLoadingPlugin.TransformerExclusions("lab.")
public final class Plugin implements IFMLLoadingPlugin {
    public String[] getASMTransformerClass() {
        return new String[]{"lab.Transformer"};
    }
    public String getModContainerClass() { return null; }
    public String getSetupClass() { return null; }
    public void injectData(Map<String, Object> data) {
        Stats.start((java.io.File) data.get("mcLocation"));
    }
    public String getAccessTransformerClass() { return null; }
}
