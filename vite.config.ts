import path from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

const rootDir = path.dirname(fileURLToPath(import.meta.url));
const host = process.env.TAURI_DEV_HOST;
const uiExtensionEntry = process.env.DATAOMNI_ENTERPRISE_UI?.trim();
const resolvedExtensionEntry = uiExtensionEntry
  ? path.resolve(rootDir, uiExtensionEntry)
  : path.resolve(rootDir, "src/enterprise/communityStub.ts");
const extensionDir = uiExtensionEntry ? path.dirname(resolvedExtensionEntry) : null;
const outDirEnv = process.env.DATAOMNI_DIST_OUT?.trim();

function isBareSpecifier(source: string): boolean {
  return (
    !source.startsWith(".")
    && !source.startsWith("/")
    && !source.startsWith("\0")
    && !source.startsWith("virtual:")
    && !/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(source)
  );
}

/**
 * 仅在外部传入 `DATAOMNI_ENTERPRISE_UI` 时启用：
 * 1. 让外部扩展目录里的裸模块依赖复用主仓 `node_modules`，杜绝双份 React/Lucide；
 * 2. 在内存里向 `src/index.css` 注入 `@source`，让 Tailwind v4 自动扫描扩展目录里的工具类。
 * 开源默认构建不挂载此插件，产物与行为 100% 不变。
 */
function uiExtensionBuildPlugin(extDir: string): Plugin {
  const normalizedExtDir = extDir.split(path.sep).join("/");
  const mainEntry = path.resolve(rootDir, "src/main.tsx");
  return {
    name: "dataomni-ui-extension",
    enforce: "pre",
    async resolveId(source, importer) {
      if (!importer || !isBareSpecifier(source) || source === "@dataomni/ui-extension") {
        return null;
      }
      const normalizedImporter = importer.split(path.sep).join("/");
      if (!normalizedImporter.startsWith(`${normalizedExtDir}/`) && normalizedImporter !== normalizedExtDir) {
        return null;
      }
      return this.resolve(source, mainEntry, { skipSelf: true });
    },
    transform(code, id) {
      const normalizedId = id.split("?")[0].split(path.sep).join("/");
      if (normalizedId.endsWith("/src/index.css") && code.includes('@import "tailwindcss";')) {
        return code.replace(
          '@import "tailwindcss";',
          `@import "tailwindcss";\n@source ${JSON.stringify(normalizedExtDir)};`,
        );
      }
      return null;
    },
  };
}

// https://vitejs.dev/config/
export default defineConfig(async () => ({
  plugins: [
    ...(extensionDir ? [uiExtensionBuildPlugin(extensionDir)] : []),
    react(),
    tailwindcss(),
  ],
  resolve: {
    alias: {
      "@dataomni/ui-extension": resolvedExtensionEntry,
    },
    dedupe: ["react", "react-dom", "lucide-react", "zustand"],
  },
  build: {
    ...(outDirEnv ? { outDir: path.resolve(rootDir, outDirEnv), emptyOutDir: true } : {}),
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    ...(extensionDir ? { fs: { allow: [rootDir, extensionDir] } } : {}),
    watch: {
      // 3. tell vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
