import js from "@eslint/js";
import tseslint from "typescript-eslint";
export default tseslint.config(js.configs.recommended, ...tseslint.configs.recommended, { files:["frontend/src/**/*.ts"], languageOptions:{ globals:{ document:"readonly", window:"readonly", localStorage:"readonly", Blob:"readonly", URL:"readonly", HTMLElement:"readonly", HTMLTextAreaElement:"readonly" } } });
