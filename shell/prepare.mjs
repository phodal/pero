import { mkdir, readFile, writeFile } from 'node:fs/promises';
import './reader/prepare.mjs';

// NSH bundles imported SVGs only from inside the app. Keep the shared glyphs as their source.
const source = new URL('../web/public/icons/', import.meta.url);
const destination = new URL('./assets/icons.generated/', import.meta.url);
await mkdir(destination, { recursive: true });
const license = await readFile(new URL('LICENSE.txt', source), 'utf8');
for (const name of ['alert-circle', 'check', 'clock', 'file-text', 'folder', 'layout-list', 'message-circle', 'x']) {
  const file = name + '.svg';
  const svg = await readFile(new URL(file, source), 'utf8');
  await writeFile(new URL(file, destination), '<!--\n' + license + '\n-->\n' + svg);
}
