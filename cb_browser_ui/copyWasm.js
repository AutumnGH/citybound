const fs = require("fs");
const path = require("path");

// Copy pkg folder to dist so server can serve it
const srcPkg = path.join(__dirname, "pkg");
const destPkg = path.join(__dirname, "dist", "pkg");
const srcPkgLocal = path.join(__dirname, "src", "pkg");

if (fs.existsSync(srcPkg)) {
    // Copy to dist
    if (fs.existsSync(destPkg)) {
        fs.rmSync(destPkg, { recursive: true });
    }
    fs.cpSync(srcPkg, destPkg, { recursive: true });
    console.log("Copied pkg to dist/pkg");

    // Copy to src/pkg for Parcel bundling
    if (fs.existsSync(srcPkgLocal)) {
        fs.rmSync(srcPkgLocal, { recursive: true });
    }
    fs.cpSync(srcPkg, srcPkgLocal, { recursive: true });
    console.log("Copied pkg to src/pkg");

    // Patch import.meta.url issue in src/pkg/cb_browser_ui.js for Parcel compatibility
    const jsFile = path.join(srcPkgLocal, "cb_browser_ui.js");
    if (fs.existsSync(jsFile)) {
        let jsContent = fs.readFileSync(jsFile, 'utf8');
        // Replace import.meta.url with a fixed path
        jsContent = jsContent.replace(
            "module_or_path = new URL('cb_browser_ui_bg.wasm', import.meta.url);",
            "module_or_path = '/pkg/cb_browser_ui_bg.wasm';"
        );
        fs.writeFileSync(jsFile, jsContent);
        console.log("Patched cb_browser_ui.js for Parcel compatibility");
    }
} else {
    console.log("pkg folder not found, skipping");
}