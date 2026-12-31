import { snapshot } from './preview.js';
const KEY = 'appel.v1';
const invoke = window.__TAURI__?.core?.invoke;
// Public Azure application ID. Never place a client secret in the launcher.
const AZURE_CLIENT_ID = 'c4c1e243-04c7-4b11-a2f9-277c70702a74';
const COSMETICS = { Cape:'Dark Cape', Banner:'Emblem Cape', Crystal:'Violet Crystal', Glasses:'Visor', Crown:'Violet Crown', Wings:'Blue Wings', Backpack:'Dark Pack', Pet:'Violet Companion' };
const LOADERS = ['Vanilla','Fabric','Forge','NeoForge'];
const CLIENT_ADAPTERS = {
  modern: { name: 'Appel Client Modern', artifact: 'appel-client-modern-1.0.0.jar', version: '1.21.11', loader: 'Fabric' },
  classic: { name: 'Appel Client Classic', artifact: 'appel-client-classic-1.0.0.jar', version: '1.8.9', loader: 'Forge' },
};
const make = (id, name, version, loader, mods, builtin = false) =>
  ({ id, name, version, loader, builtin, java:'', ram:3, closeAfter:false, appelFeatures:true, mods: mods.map(n => ({ name:n, on:true })), cosmetics:{} });
const defaults = () => ({ active:'modern', profiles:[
  make('modern','Appel Client Modern','1.21.11','Fabric',['Sodium','Lithium','FerriteCore','ImmediatelyFast','EntityCulling','Mod Menu'],true),
  make('classic','Appel Client Classic','1.8.9','Forge',['OptiFine (manual install)'],true)] });
let state = defaults(), page = 'Home', logs = [], problem = '', account = null;
try { state = JSON.parse(localStorage.getItem(KEY)) ?? state; } catch { problem = 'Saved data could not be read, so defaults were loaded.'; }

const $ = s => document.querySelector(s);
const esc = s => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const active = () => state.profiles.find(p => p.id === state.active) ?? state.profiles[0];
const adapterFor = p => Object.values(CLIENT_ADAPTERS).find(a => a.version === p.version && a.loader === p.loader) ?? null;
const adapterLabel = p => p.appelFeatures === false ? 'Launcher only' : (adapterFor(p)?.name ?? 'No compatible Appel adapter');
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(state)); } catch { toast('Could not save changes'); } };
const log = m => logs.push(`${new Date().toLocaleTimeString()} ${m}`);
function toast(m) { const t = $('#toast'); t.textContent = m; t.className = 'show'; setTimeout(() => t.className = '', 3000); }

export function javaFor(v) {
  const [a, b = 0, c = 0] = v.split('.').map(Number);
  if (a >= 26) return 25;
  if (b >= 21 || (b === 20 && c >= 5)) return 21;
  return b >= 18 ? 17 : b === 17 ? 16 : 8;
}
export function check(p) {
  if (!/^(1\.\d{1,2}(\.\d{1,2})?|2\d\.\d(\.\d)?)$/.test(p.version)) return 'Enter a release version such as 1.21.11.';
  const [a, b, c = 0] = p.version.split('.').map(Number);
  if (p.loader === 'Fabric' && a === 1 && b < 14) return 'Official Fabric starts at 1.14.';
  if (p.loader === 'NeoForge' && a === 1 && (b < 20 || (b === 20 && c < 1))) return 'NeoForge starts at 1.20.1.';
  if (!(p.ram >= 1 && p.ram <= 6)) return 'RAM must be between 1 and 6 GB.';
  return '';
}

const btn = (act, label, id = '', off = false) => `<button class="btn" data-act="${act}" data-id="${esc(id)}" ${off ? 'disabled' : ''}>${label}</button>`;
const field = (label, key, value, extra = '') => `<label class="row">${label}<input class="btn" data-key="${key}" value="${esc(value)}" ${extra}></label>`;
const picker = () => `<select data-key="active" aria-label="Profile">${state.profiles.map(p => `<option value="${esc(p.id)}" ${p.id === state.active ? 'selected' : ''}>${esc(p.name)}</option>`).join('')}</select>`;
const info = p => `${esc(p.loader)} ${esc(p.version)}, Java ${javaFor(p.version)}, ${p.ram} GB · ${esc(adapterLabel(p))}`;

const pages = {
  Home: p => `<div class="topbar">${picker()}${btn('signin','Sign in with Microsoft')}</div>
    <section class="hero"><div><h1>${esc(p.name)}</h1><p class="muted">${info(p)}</p><button class="play" data-act="play">Play</button></div></section>
    <section class="panel">${p.backendMessage ? esc(p.backendMessage) : 'Backend ready to prepare this profile. Game files are not installed yet.'}</section>`,
  Profiles: () => `<h1>Profiles</h1><div class="actions">${btn('new','New installation')}<label class="btn">Import<input type="file" accept=".json" data-key="import" hidden></label></div>
    <div class="grid">${state.profiles.map(p => `<article class="panel card ${p.id === state.active ? 'on' : ''}"><h2>${esc(p.name)}</h2>
    <p class="muted">${info(p)}<br>Java path: ${esc(p.java || 'not set')}<br>${p.mods.filter(m => m.on).length} mods planned, 0 installed<br>Appel adapter: ${esc(adapterLabel(p))}<br>Folder: instances/${esc(p.id)}</p>
    <div class="actions">${btn('select','Select',p.id)}${btn('rename','Rename',p.id)}${btn('copy','Duplicate',p.id)}${btn('export','Export',p.id)}${btn('open','Open folder',p.id)}${btn('delete','Delete',p.id,p.builtin || p.id === state.active)}</div></article>`).join('')}</div>`,
  Cosmetics: p => `<h1>Cosmetics</h1><p class="muted">For ${esc(p.name)}. Drag a preview to turn it.</p><div class="grid">${Object.entries(COSMETICS).map(([cat, name]) =>
    `<article class="panel card ${p.cosmetics[cat] ? 'on' : ''}"><img class="thumb" data-model="${name}" alt="${name}" draggable="false"><strong>${cat}</strong>${btn('equip', p.cosmetics[cat] ? 'Unequip' : 'Equip', cat)}</article>`).join('')}</div>`,
  Settings: p => `<h1>Settings</h1>${picker()}<section class="panel">
    ${p.builtin ? '' : field('Minecraft version','version',p.version) + `<label class="row">Loader<select data-key="loader">${LOADERS.map(l => `<option ${l === p.loader ? 'selected' : ''}>${l}</option>`).join('')}</select></label>`}
    <label class="row">Appel in-game features<small>${adapterFor(p)?.artifact ?? 'No compatible adapter for this profile'}</small><input type="checkbox" data-key="appelFeatures" ${p.appelFeatures !== false ? 'checked' : ''}></label>
    ${field(`Java ${javaFor(p.version)} executable path`,'java',p.java)}${field('RAM (GB)','ram',p.ram,'type="number" min="1" max="6" step="0.5"')}
    ${field('Close launcher after start','closeAfter','',`type="checkbox" ${p.closeAfter ? 'checked' : ''}`)}</section>
    <section class="panel"><h2>Third-party mods</h2>${p.mods.map((m, i) => `<div class="row">${esc(m.name)}<span class="actions">${btn('toggle', m.on ? 'Disable' : 'Enable', i)}${btn('unmod','Remove',i)}</span></div>`).join('')}${btn('addmod','Add mod to list')}</section>`,
  Logs: () => `<h1>Launcher logs</h1><pre class="panel">${esc(logs.join('\n') || 'Nothing logged yet.')}</pre>`,
};

function render() {
  $('#nav').innerHTML = Object.keys(pages).map(n => `<button data-page="${n}" ${n === page ? 'aria-current="page"' : ''}>${n}</button>`).join('');
  $('#view').innerHTML = `<div class="page">${problem ? `<div class="panel error" role="alert">${esc(problem)}</div>` : ''}${pages[page](active())}</div>`;
  document.querySelectorAll('[data-model]').forEach(async img => {
    try { img.src = await snapshot(img.dataset.model); }
    catch (e) { log(e.message); img.alt = 'Preview unavailable'; }
  });
}

// Imports are rebuilt field by field; folder ids are always generated here.
function clean(raw) {
  const p = make(crypto.randomUUID(), String(raw.name || 'Imported').slice(0, 40), String(raw.version), LOADERS.includes(raw.loader) ? raw.loader : 'Vanilla', []);
  p.ram = Number(raw.ram) || 3;
  p.appelFeatures = raw.appelFeatures !== false;
  p.mods = (Array.isArray(raw.mods) ? raw.mods : []).slice(0, 200).map(m => ({ name: String(m?.name).slice(0, 60), on: !!m?.on }));
  return p;
}

const actions = {
  async signin() {
    if (!invoke) { toast('Start the Tauri desktop app before signing in.'); return; }
    toast('Opening Microsoft sign-in…');
    try {
      account = await invoke('microsoft_login', { clientId: AZURE_CLIENT_ID });
      toast(`Signed in as ${account.name}`);
      log(`Microsoft sign-in succeeded for ${account.name}`);
    } catch (error) {
      problem = String(error);
      log(`Microsoft sign-in failed: ${problem}`);
    }
  },
  async play() {
    const p = active();
    problem = check(p);
    if (problem) { log(`${p.name}: ${problem}`); return; }
    if (!invoke) { problem = 'The Tauri backend is not available. Start the desktop app with npm run tauri dev.'; return; }
    try {
      const status = await invoke('prepare_profile', { profileId: p.id, version: p.version, loader: p.loader, javaPath: p.java || '', ram: Number(p.ram) || 3 });
      p.backendReady = true;
      p.backendMessage = status.message;
      p.java = status.java_executable || p.java;
      log(`${p.name}: ${status.message} (${status.folders.root})`);
      toast(status.message);
    } catch (error) {
      problem = String(error);
      log(`${p.name}: ${problem}`);
    }
  },
  async open(id) {
    if (!invoke) { toast('Open this inside the Tauri desktop app.'); return; }
    try { await invoke('open_profile_folder', { profileId: id }); }
    catch (error) { problem = String(error); log(problem); }
  },
  select: id => state.active = id,
  new() { const p = make(crypto.randomUUID(), 'New installation', '1.21.11', 'Vanilla', []); p.appelFeatures = false; state.profiles.push(p); state.active = p.id; page = 'Settings'; },
  rename(id) { const p = state.profiles.find(x => x.id === id), n = prompt('New name', p.name)?.trim(); if (n) p.name = n.slice(0, 40); },
  copy(id) { const p = structuredClone(state.profiles.find(x => x.id === id)); Object.assign(p, { id: crypto.randomUUID(), name: p.name + ' copy', builtin: false }); state.profiles.push(p); },
  delete(id) { if (confirm('Delete this installation?')) state.profiles = state.profiles.filter(p => p.id !== id); },
  export(id) { const { name, version, loader, ram, mods } = state.profiles.find(x => x.id === id);
    const a = document.createElement('a'); a.href = 'data:application/json,' + encodeURIComponent(JSON.stringify({ name, version, loader, ram, mods })); a.download = 'instance.json'; a.click(); },
  equip(cat) { const c = active().cosmetics; if (c[cat]) delete c[cat]; else c[cat] = COSMETICS[cat]; },
  toggle: i => active().mods[i].on ^= true,
  unmod: i => active().mods.splice(i, 1),
  addmod() { const n = prompt('Mod name')?.trim(); if (n) active().mods.push({ name: n.slice(0, 60), on: true }); },
};

document.addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b) return;
  if (b.dataset.page) { page = b.dataset.page; problem = ''; }
  else {
    problem = '';
    const result = actions[b.dataset.act]?.(b.dataset.id);
    if (result?.then) {
      result.then(() => { save(); render(); }).catch(error => { problem = String(error); save(); render(); });
      return;
    }
    save();
  }
  render();
});
document.addEventListener('change', async e => {
  const t = e.target, key = t.dataset.key; if (!key) return;
  problem = '';
  if (key === 'import') {
    try { const p = clean(JSON.parse(await t.files[0].text())); const bad = check(p); if (bad) throw new Error(bad); state.profiles.push(p); }
    catch (err) { problem = 'Import failed: ' + err.message; log(problem); }
  } else if (key === 'active') state.active = t.value;
  else { const p = active(); p[key] = t.type === 'checkbox' ? t.checked : key === 'ram' ? Number(t.value) : t.value.trim(); problem = check(p); }
  save(); render();
});
let drag;
document.addEventListener('pointerdown', e => { if (e.target.dataset.model) drag = { img: e.target, x: e.clientX }; });
document.addEventListener('pointerup', async e => { if (drag) { const d = drag; drag = null; try { d.img.src = await snapshot(d.img.dataset.model, 0.35 + (d.x - e.clientX) / 60); } catch {} } });
render();

async function checkLauncherUpdate() {
  if (!invoke) return;
  try {
    const update = await invoke('check_for_update');
    if (!update?.available) return;
    const notes = update.notes ? `\n\n${update.notes}` : '';
    if (confirm(`Appel Client ${update.version} is available.${notes}\n\nUpdate the launcher now?`)) {
      toast('Downloading launcher update…');
      await invoke('install_update', { update });
    }
  } catch (error) {
    // Update servers may be unavailable; never block the launcher from opening.
    log(`Update check skipped: ${error}`);
  }
}

checkLauncherUpdate();
