// The service worker, which shows the messages that come while no tab of the
// app is open. Each account has a registration of its own, at push/<account>/,
// as the browser gives each one push subscription and the accounts' pushes
// may be signed by different app servers (src/push.rs).
//
// A push says only that something waits, and on Matrix which event. An open
// tab gets the message itself and notifies as it always does. Without one,
// this worker starts the account in the module of web-wake to fetch and
// decrypt the message. Where that fails, or a passphrase locks the accounts,
// the notification says no more than that there is a message.
'use strict';

const HOME = new URL('./', self.location).href;
// Which build of the module goes with this script; scripts/build-web.sh
// fills it in, so that a new build is also a new service worker.
const BUILD = '@BUILD@';
const WAKE = `${HOME}wake_bg.wasm?v=${BUILD}`;
const CACHE = `@APP@-wake-${BUILD}`;
try {
  importScripts(`${HOME}wake.js?v=${BUILD}`);
} catch (error) {
  console.warn('messages cannot be read without a tab:', error);
}
const ACCOUNT = decodeURIComponent(self.registration.scope.replace(/\/$/, '').split('/').pop());
// How long an open tab has to answer: one the browser froze never does.
const ANSWER_MS = 2000;
// The same where the user clicked something: only for about a second after that
// do all browsers let the app come to the front.
const CLICK_ANSWER_MS = 500;
// How long a hidden tab has to show its notification before the push counts
// as handled. Browsers show one of their own for a push that shows nothing.
const SHOW_MS = 6000;
// How long reading the messages may take. Browsers stop a service worker
// that handles a push for longer than about half a minute.
const WAKE_MS = 20000;
// Tabs share this lock while they use the accounts; reading messages here
// needs it alone. A tab that opens asks for it on the channel.
const LOCK = '@APP@-accounts';
const CHANNEL = '@APP@-wake';
// The tag of the notification that only counts the account's messages, and the
// file that says whether to show no others (caelum-core's
// hidden_notifications.rs), with the database that has it (fs.rs).
const HIDDEN_TAG = `new-messages ${ACCOUNT}`;
const HIDDEN_FILE = '/@APP@/hidden-notifications.json';
const FILES = { database: '@APP@-files', store: 'files' };

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

self.addEventListener('install', () => self.skipWaiting());

// Keeps the module, so that a push need not load it.
self.addEventListener('activate', (event) => event.waitUntil(keepModule()));

self.addEventListener('push', (event) => event.waitUntil(pushed(event.data)));

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  event.waitUntil(open(event.notification, event.action));
});

async function tabs() {
  const all = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
  return all.filter((client) => client.url.startsWith(HOME));
}

// Whether a tab runs the app with this account, and is not frozen.
function answers(tab, ms = ANSWER_MS) {
  return new Promise((resolve) => {
    const { port1, port2 } = new MessageChannel();
    port1.onmessage = () => resolve(true);
    setTimeout(() => resolve(false), ms);
    tab.postMessage({ caelum: 'pushed', account: ACCOUNT }, [port2]);
  });
}

async function keepModule() {
  try {
    const cache = await caches.open(CACHE);
    if (!await cache.match(WAKE)) await cache.add(WAKE);
    const old = (await caches.keys()).filter((k) => k.startsWith('@APP@-wake-') && k !== CACHE);
    await Promise.all(old.map((k) => caches.delete(k)));
  } catch (error) {
    console.warn('cannot keep the module that reads messages:', error);
  }
}

async function loadModule() {
  const kept = await (await caches.open(CACHE)).match(WAKE);
  await wasm_bindgen({ module_or_path: kept ?? await fetch(WAKE) });
}

// Shows what the account notifies, with the sender's picture if there is
// one, or takes back what was read elsewhere. Someone who calls stays until
// the user answers or declines. One that only counts the messages, `counts` of
// them, is silent, and goes once the user looks at the app.
async function show(tag, title, body, picture, call, counts = 0) {
  if (title !== undefined) {
    await self.registration.showNotification(title, {
      body,
      tag,
      icon: picture ?? `${HOME}icons/icon-192.png`,
      requireInteraction: call,
      silent: tag === HIDDEN_TAG,
      data: tag === HIDDEN_TAG ? { waiting: true, counts } : null,
      actions: call
        ? [{ action: 'answer', title: 'Answer' }, { action: 'decline', title: 'Decline' }]
        : [],
    });
    return;
  }
  for (const shown of await self.registration.getNotifications({ tag })) shown.close();
}

// Whether the user has notifications hide what they are about. Asked where the
// module cannot say.
async function hides() {
  let database;
  try {
    database = await new Promise((resolve, reject) => {
      const request = indexedDB.open(FILES.database);
      // Only the app may create it.
      request.onupgradeneeded = () => request.transaction.abort();
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    const bytes = await new Promise((resolve, reject) => {
      const files = database.transaction(FILES.store).objectStore(FILES.store);
      const request = files.get(HIDDEN_FILE);
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    return bytes !== undefined && JSON.parse(new TextDecoder().decode(bytes)).on === true;
  } catch (error) {
    console.warn('cannot tell whether notifications are hidden:', error);
    return false;
  } finally {
    database?.close();
  }
}

// The run under way, for what comes meanwhile, and whether the module is there
// to be told of it.
let running = null;
let loaded = false;

// Reads what the push is about with the account itself, and notifies it.
// Resolves with whether it notified anything.
async function read(content) {
  const done = await run(
    () => wasm_bindgen.pushed(content, WAKE_MS),
    (ms) => wasm_bindgen.wake(ACCOUNT, content, ms, show));
  return done !== null && done.shown;
}

// Declines the call whose notification has this tag. Resolves with whether it
// rings no more, which it does on where the account cannot be used here.
async function decline(tag) {
  const done = await run(
    () => wasm_bindgen.declined(tag),
    (ms) => wasm_bindgen.decline(tag, ms, show));
  return done !== null && !done.rings(tag);
}

// Has the run under way see to something with `tell`, or starts one with
// `start` where there is none or it is about to end. Resolves with what came
// of all that the run did, or null if there was none.
async function run(tell, start) {
  if (typeof wasm_bindgen === 'undefined' || !navigator.locks) return null;
  while (running) {
    if (loaded && tell()) return running;
    // It may only be about to start, which is no reason to wait for its end.
    await Promise.race([running, sleep(200)]);
  }
  running = alone(start).catch((error) => {
    console.warn('cannot use the account without a tab:', error);
    return null;
  });
  try {
    return await running;
  } finally {
    running = null;
  }
}

// Runs `start` with the accounts to itself, for as long as it may take.
async function alone(start) {
  const end = Date.now() + WAKE_MS;
  // Another account may be reading its messages.
  while (Date.now() < end) {
    const ran = await navigator.locks.request(LOCK, { ifAvailable: true }, async (lock) => {
      if (!lock) return null;
      const channel = new BroadcastChannel(CHANNEL);
      let wanted = false;
      channel.onmessage = () => {
        wanted = true;
        if (loaded) wasm_bindgen.stop();
      };
      try {
        await loadModule();
        loaded = true;
        if (wanted) return { done: null };
        return { done: await start(Math.max(end - Date.now(), 0)) };
      } finally {
        channel.close();
      }
    });
    if (ran) return ran.done;
    if ((await tabs()).length) return null;
    await sleep(500);
  }
  return null;
}

async function pushed(data) {
  const open = await tabs();
  const answered = await Promise.all(open.map((tab) => answers(tab)));
  if (answered.includes(true)) {
    if (open.some((tab, i) => answered[i] && tab.visibilityState === 'visible')) return;
    for (let waited = 0; waited < SHOW_MS; waited += 250) {
      if ((await self.registration.getNotifications()).length) return;
      await sleep(250);
    }
    return;
  }
  if (!open.length && await read(new Uint8Array(data?.arrayBuffer() ?? 0))) {
    // This says more than that a message waits.
    for (const shown of await self.registration.getNotifications()) {
      if (shown.data?.waiting && shown.tag !== HIDDEN_TAG) shown.close();
    }
    return;
  }
  // A tab that opened meanwhile has the accounts, once it is loaded.
  for (let attempt = 0; attempt < 3; attempt++) {
    const opened = (await tabs()).filter((tab) => !open.some((old) => old.id === tab.id));
    if (!opened.length) break;
    if ((await Promise.all(opened.map((tab) => answers(tab)))).includes(true)) return;
  }
  if (await hides()) {
    const [earlier] = await self.registration.getNotifications({ tag: HIDDEN_TAG });
    const count = (earlier?.data?.counts ?? 0) + 1;
    const body = count === 1 ? 'You have 1 new message' : `You have ${count} new messages`;
    await show(HIDDEN_TAG, '@NAME@', body, undefined, false, count);
    return;
  }
  let room;
  try {
    room = data.json().notification.room_id;
  } catch {
    // It names no room.
  }
  // One notification for the account, however many messages wait. Opening it
  // opens their conversation if they are all in one.
  const waiting = (await self.registration.getNotifications()).filter((n) => n.data?.waiting);
  const earlier = waiting.find((n) => n.tag !== HIDDEN_TAG);
  let conversation = room ? `${ACCOUNT}\n${room}` : null;
  if (earlier && earlier.data.conversation !== conversation) conversation = null;
  await self.registration.showNotification(earlier ? 'New messages' : 'New message', {
    body: 'Open @NAME@ to read.',
    icon: `${HOME}icons/icon-192.png`,
    tag: `${ACCOUNT}\n`,
    renotify: true,
    data: { waiting: true, conversation },
  });
}

async function open(notification, action) {
  const conversation = notification.data?.waiting ? notification.data.conversation : notification.tag;
  if (action !== 'decline') {
    await bring(conversation, action);
  } else if (!await declineBehind(conversation) && !await bring(conversation, action)) {
    // It rings on for the caller. Another click may open the app.
    const body = 'Could not decline this call. Open @NAME@ to decline it.';
    await show(notification.tag, notification.title, body, notification.icon || undefined, true);
  }
}

// Declines a call without the app coming to the front. Resolves with whether
// that worked, or it was over.
async function declineBehind(conversation) {
  // A tab has the accounts, unless the browser froze it.
  const told = async (open, ms) => {
    const answered = await Promise.all(open.map((tab) => answers(tab, ms)));
    const there = open.filter((_, i) => answered[i]);
    for (const tab of there) tab.postMessage({ caelum: 'open', conversation, action: 'decline' });
    return there.length > 0;
  };
  const open = await tabs();
  if (open.length) return told(open, CLICK_ANSWER_MS);
  if (await decline(conversation)) return true;
  // A tab that opened meanwhile has them, once it is loaded.
  for (let attempt = 0; attempt < 3; attempt++) {
    const opened = await tabs();
    if (!opened.length) return false;
    if (await told(opened, ANSWER_MS)) return true;
  }
  return false;
}

// Brings the app to the front to do `action` there. Resolves with whether the
// browser let it.
async function bring(conversation, action) {
  const open = await tabs();
  const tab = open.find((t) => t.visibilityState === 'visible') ?? open[0];
  let brought = true;
  if (tab) {
    try {
      await tab.focus();
    } catch {
      // The browser may want the click to be more recent.
      brought = false;
    }
    if (conversation) tab.postMessage({ caelum: 'open', conversation, action });
    return brought;
  }
  try {
    await self.clients.openWindow(
      HOME + (conversation ? `#${action || 'open'}=${encodeURIComponent(conversation)}` : ''));
  } catch (error) {
    console.warn('cannot open the app:', error);
    brought = false;
  }
  return brought;
}
