// Writes app/lessons.js as JSON for the iPhone app. Run it after any change to lessons.js.
//   node tools/export_lessons.mjs           writes ios/src/lessons.json
//   node tools/export_lessons.mjs --check   fails if that file is out of date
import { readFileSync, writeFileSync } from 'node:fs';
import { UNITS, LESSONS } from '../app/lessons.js';

const file = new URL('../ios/src/lessons.json', import.meta.url);
const json = JSON.stringify({ units: UNITS, lessons: LESSONS }, null, 1) + '\n';
if (process.argv.includes('--check')) {
  let now = '';
  try { now = readFileSync(file, 'utf8'); } catch { /* Reported below. */ }
  if (now !== json) { console.error('ios/src/lessons.json is out of date. Run: node tools/export_lessons.mjs'); process.exit(1); }
  console.log(`ios/src/lessons.json matches app/lessons.js (${LESSONS.length} lessons)`);
} else {
  writeFileSync(file, json);
  console.log(`Wrote ${LESSONS.length} lessons to ios/src/lessons.json`);
}
