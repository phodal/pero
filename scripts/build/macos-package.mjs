// Portable macOS development package. Agent CLIs are supplied by the user.
import { cpSync, mkdirSync, readFileSync, writeFileSync, rmSync, readdirSync, statSync, renameSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { stageWorkbench } from './workbench-payload.mjs';
import { Product } from '../../packages/product/product.ts';
import { writeIcns } from '../lib/macos-icon.mjs';
import { createMacOSDmg } from '../lib/macos-dmg.mjs';
const root = resolve(import.meta.dirname, '../..');
if (process.platform !== 'darwin') throw new Error('macOS packaging requires macOS.');
const staged = process.env.PERO_PRODUCT_PAYLOAD;
const product = Product.parse(JSON.parse(readFileSync(staged ? join(staged, 'product.json') : resolve(root, 'products/pero.json'), 'utf8')));
const destination = staged ? resolve(staged, '../package-' + product.id) : resolve(root, 'target/package');
const name = staged ? product.name : `${product.name} Electron`;
const artifactStem = staged ? product.artifactStem() : `${product.artifactStem()}-Electron`;
const output = join(destination, `${name}.app`);
const source = resolve(root, 'node_modules/electron/dist/Electron.app');
mkdirSync(destination, { recursive: true });
rmSync(output, { recursive: true, force: true });
cpSync(source, output, { recursive: true, verbatimSymlinks: true });
renameSync(join(output, 'Contents/MacOS/Electron'), join(output, 'Contents/MacOS/Pero'));
const resources = join(output, 'Contents/Resources');
rmSync(join(resources, 'default_app.asar'), { force: true });
const frameworkResources = join(output, 'Contents/Frameworks/Electron Framework.framework/Versions/A/Resources');
for (const directory of [resources, frameworkResources]) {
  for (const name of readdirSync(directory)) {
    if (name.endsWith('.lproj') && !['en.lproj', 'en_US.lproj', 'zh_CN.lproj'].includes(name)) {
      rmSync(join(directory, name), { recursive: true });
    }
  }
}
const payload = join(resources, 'app');
if (staged) {
  cpSync(staged, payload, { recursive: true, verbatimSymlinks: true });
} else {
await stageWorkbench(payload, product);
}
// Generate platform assets from the Product's SVG; keep generated binaries out of source.
if (product.icon || !staged) {
  writeIcns(product.icon ? resolve(staged || resolve(root, 'products'), product.icon) : resolve(root, 'resources/brand/app-icon.svg'), join(resources, 'product.icns'));
  rmSync(join(resources, 'electron.icns'), { force: true });
}
const plist = join(output, 'Contents/Info.plist');
let content = readFileSync(plist, 'utf8')
  .replace(/(<key>CFBundleExecutable<\/key>\s*)<string>Electron<\/string>/, '$1<string>Pero</string>')
  .replace('<string>com.github.Electron</string>', `<string>${product.id}</string>`)
  .replace(/(<key>CFBundle(?:DisplayName|Name)<\/key>\s*)<string>Electron<\/string>/g, `$1<string>${name}</string>`)
;
if (!staged) content = content.replace('</dict>\n</plist>', '<key>CFBundleURLTypes</key><array><dict><key>CFBundleURLName</key><string>Pero Desktop</string><key>CFBundleURLSchemes</key><array><string>pero</string></array></dict></array></dict>\n</plist>');
content = content.replace(/(<key>CFBundleShortVersionString<\/key>\s*<string>)[^<]+/, `$1${product.version}`);
if (product.icon || !staged) content = content.replace(/(<key>CFBundleIconFile<\/key>\s*<string>)[^<]+/, '$1product.icns');
writeFileSync(plist, content);
execFileSync('/usr/bin/plutil', ['-lint', plist], { stdio: 'inherit' });
execFileSync('/usr/bin/codesign', ['--force', '--deep', '--sign', '-', output], { stdio: 'pipe' });
execFileSync('/usr/bin/codesign', ['--verify', '--deep', '--strict', output], { stdio: 'pipe' });
const image = join(destination, `${artifactStem}-macos-${process.arch}.dmg`);
rmSync(image, { force: true });
createMacOSDmg(output, name, image);
function bytes(path) {
  const stat = statSync(path);
  return stat.isDirectory() ? readdirSync(path, { withFileTypes: true }).reduce((total, entry) => total + (entry.isSymbolicLink() ? 0 : bytes(join(path, entry.name))), 0) : stat.size;
}
const report = { app: output, appBytes: bytes(output), dmg: image, dmgBytes: statSync(image).size, limitBytes: product.macosDownloadLimitBytes() ?? null, bundledAgentCLIs: false };
writeFileSync(join(destination, 'size.json'), JSON.stringify(report, null, 2) + '\n');
console.log(report);
if (report.limitBytes && report.dmgBytes >= report.limitBytes) throw new Error(`DMG exceeds the ${report.limitBytes / 1_000_000} MB download budget. See target/package/size.json.`);
