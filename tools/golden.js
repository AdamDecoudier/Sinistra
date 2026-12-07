// Génère crates/sinistra-core/tests/fixtures/web-golden.json à partir de l'outil web.
//
// Ce fichier de référence contient, pour une série de cas, le résultat exact de la fonction
// compute() de web/index.html, ainsi que la géométrie du clavier et la table des scancodes.
// Les tests Rust de sinistra-core vérifient qu'ils donnent exactement les mêmes résultats.
//
// Utilisation (Node.js + Playwright + Chromium) :
//   node tools/golden.js
// À relancer après toute modification de l'algorithme dans web/index.html.

const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const root = path.join(__dirname, '..');
const OUT = path.join(root, 'crates/sinistra-core/tests/fixtures/web-golden.json');

const actsWithout = off => ({ actsOff: off });

const CASES = [
  ['auto', { mode: 'auto' }],
  ['move-ijkl', { mode: 'move', move: { up: 'KeyI', left: 'KeyJ', down: 'KeyK', right: 'KeyL' } }],
  ['move-oklm', { mode: 'move', move: { up: 'KeyO', left: 'KeyK', down: 'KeyL', right: 'Semicolon' } }],
  ['move-fleches', { mode: 'move', move: { up: 'ArrowUp', left: 'ArrowLeft', down: 'ArrowDown', right: 'ArrowRight' } }],
  ['move-pave', { mode: 'move', move: { up: 'Numpad8', left: 'Numpad4', down: 'Numpad5', right: 'Numpad6' } }],
  ['move-ijkl-sans-miroir', { mode: 'move', mirror: false, move: { up: 'KeyI', left: 'KeyJ', down: 'KeyK', right: 'KeyL' } }],
  ['move-ijkl-sans-espace', { mode: 'move', keep: false, move: { up: 'KeyI', left: 'KeyJ', down: 'KeyK', right: 'KeyL' } }],
  ['move-fleches-sans-miroir-sans-espace', { mode: 'move', mirror: false, keep: false, move: { up: 'ArrowUp', left: 'ArrowLeft', down: 'ArrowDown', right: 'ArrowRight' } }],
  ['move-tfgh-chevauchement', { mode: 'move', move: { up: 'KeyT', left: 'KeyF', down: 'KeyG', right: 'KeyH' } }],
  ['move-mixte', { mode: 'move', move: { up: 'ArrowUp', left: 'Numpad4', down: 'KeyB', right: 'Enter' } }],
  ['auto-retouches-echange', { mode: 'auto', ov: { KeyE: 'KeyP', KeyQ: 'KeyI' } }],
  ['auto-retouche-sur-deplacement-ignoree', { mode: 'auto', ov: { KeyE: 'KeyO' } }],
  ['auto-espace-deplace', { mode: 'auto', ov: { Space: 'KeyB' } }],
  ['auto-actions-desactivees', { mode: 'auto', ...actsWithout(['Space', 'ShiftLeft', 'Digit1', 'Digit2', 'Digit3', 'Digit4', 'Digit5']) }],
  ['move-oklm-retouches', { mode: 'move', move: { up: 'KeyO', left: 'KeyK', down: 'KeyL', right: 'Semicolon' }, ov: { KeyR: 'Numpad0', Tab: 'Enter' } }],
  ['miroir', { mode: 'mirror' }],
  ['miroir-sans-modificateurs', { mode: 'mirror', mods: false }],
  ['miroir-actions-desactivees', { mode: 'mirror', ...actsWithout(['KeyE', 'KeyQ']) }],
  ['auto-touches-ajoutees', { mode: 'auto', actsAdd: ['KeyP', 'Enter', 'F5', 'Escape', 'KeyH', 'Numpad5', 'ArrowUp'] }],
  ['auto-touche-ajoutee-retouchee', { mode: 'auto', actsAdd: ['F1', 'KeyY'], ov: { F1: 'KeyU', KeyY: 'F2' } }],
  ['auto-clavier-complet', { mode: 'auto', actsAdd: 'tout' }],
  ['move-ijkl-clavier-complet', { mode: 'move', move: { up: 'KeyI', left: 'KeyJ', down: 'KeyK', right: 'KeyL' }, actsAdd: 'tout' }],
  ['move-fleches-sans-miroir-clavier-complet', { mode: 'move', mirror: false, move: { up: 'ArrowUp', left: 'ArrowLeft', down: 'ArrowDown', right: 'ArrowRight' }, actsAdd: 'tout' }],
  ['miroir-touches-ajoutees', { mode: 'mirror', actsAdd: ['F5', 'KeyP'] }],
];

// Exports JSON complets (avec l'option « Jeu en QWERTY ») : comparés à Profile::from_settings.
const EXPORTS = [
  ['auto-azerty-jeu-qwerty', { mode: 'auto', layout: 'azerty', jeu: 'qwerty' }],
  ['auto-qwerty-jeu-qwerty-sans-effet', { mode: 'auto', layout: 'qwerty', jeu: 'qwerty' }],
  ['move-ijkl-azerty-jeu-qwerty', { mode: 'move', layout: 'azerty', jeu: 'qwerty', move: { up: 'KeyI', left: 'KeyJ', down: 'KeyK', right: 'KeyL' } }],
  ['move-zqsd-sur-place-jeu-qwerty', { mode: 'move', layout: 'azerty', jeu: 'qwerty', mirror: false, move: { up: 'KeyW', left: 'KeyA', down: 'KeyS', right: 'KeyD' } }],
  ['miroir-azerty-jeu-qwerty', { mode: 'mirror', layout: 'azerty', jeu: 'qwerty' }],
  ['auto-clavier-complet-jeu-qwerty', { mode: 'auto', layout: 'azerty', jeu: 'qwerty', actsAdd: 'tout' }],
  ['auto-azerty-jeu-clavier', { mode: 'auto', layout: 'azerty', jeu: 'clavier' }],
];

(async () => {
  let html = fs.readFileSync(path.join(root, 'web/index.html'), 'utf8');
  const hook = 'function start(d){';
  if (html.split(hook).length !== 2) throw new Error('point d\'accroche introuvable dans web/index.html');
  html = html.replace(hook,
    'globalThis.__web={sc:SC,keys:K.map(k=>({code:k.c,x:k.x,y:k.y,w:k.w,h:k.h})),acts:ACT0,' +
    'run:st=>{S=Object.assign(def(),st);if(st.actsOff)S.acts=S.acts.map(a=>({...a,on:!st.actsOff.includes(a.src)}));' +
    'if(st.actsAdd){const add=st.actsAdd==="tout"?K.map(k=>k.c).filter(c=>!BAN.has(c)&&!S.acts.some(a=>a.src===c)):st.actsAdd;' +
    'S.acts=S.acts.concat(add.map(src=>({src,name:"",on:true})));}delete S.actsAdd;' +
    'delete S.actsOff;return {etat:{mode:S.mode,move:S.move,mirror:S.mirror,keep:S.keep,mods:S.mods,acts:S.acts,ov:S.ov},attendu:compute()};},' +
    'exportCase:st=>{globalThis.__web.run(st);S.layout=st.layout;S.jeu=st.jeu;S.fmt="json";R=compute();' +
    'return {etat:{mode:S.mode,move:S.move,mirror:S.mirror,keep:S.keep,mods:S.mods,acts:S.acts,ov:S.ov,jeu:S.jeu},disposition:S.layout,attendu:JSON.parse(exportText())};},' +
    'exportAuto:()=>{S=def();S.fmt="json";R=compute();return JSON.parse(exportText());}};\n' + hook);

  const browser = await chromium.launch();
  const page = await browser.newPage();
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.setContent(html);
  await page.waitForFunction(() => globalThis.__web);
  const data = await page.evaluate(([cases, exps]) => {
    const w = globalThis.__web;
    return {
      scancodes: Object.fromEntries(Object.entries(w.sc).map(([c, s]) => [c, parseInt(s, 16)])),
      touches: w.keys,
      actions_par_defaut: w.acts.map(([src, nom]) => ({ src, nom })),
      cas: cases.map(([nom, st]) => ({ nom, ...w.run(st) })),
      export_json_auto: w.exportAuto(),
      exports: exps.map(([nom, st]) => ({ nom, ...w.exportCase(st) })),
    };
  }, [CASES, EXPORTS]);
  await browser.close();
  if (errors.length) throw new Error('erreurs JavaScript : ' + errors.join(' | '));

  fs.mkdirSync(path.dirname(OUT), { recursive: true });
  fs.writeFileSync(OUT, JSON.stringify(data, null, 1) + '\n');
  console.log(`${data.exports.length} exports, ${data.cas.length} cas, ${data.touches.length} touches -> ${path.relative(root, OUT)}`);
})().catch(e => { console.error(e); process.exit(1); });
