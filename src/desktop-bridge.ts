import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';

type Language = 'zh' | 'ja' | 'en' | 'ko';
type ClientKind = 'vanilla' | 'koishipro' | 'ygopro2' | 'mdpro3';
type Settings = {
  player: { launchName: string };
  server: { gameHost: string; gamePort: number; apiBaseUrl: string };
  game: { executable: string };
  ui: { language: Language; replayEnvironmentPrompt?: boolean };
};
type BackupRequest = { path: string; token: string };
type BackupDecision = { token: string; action: 'drop' | 'restore' };
type ScriptResult = { status: string; files: string[]; backupRequests?: BackupRequest[] };
type ScriptState = {
  commit: string | null;
  canRestore: boolean;
  updatedAt: number | null;
  tree: string | null;
  environmentChoice: string | null;
  installedEnvironment: string | null;
};
type RuleEnvironment = { id: string; effectiveFromUnix: number | null; specials: { commit: string; tree706: string } };
type EnvironmentList = { master: string; environments: RuleEnvironment[] };
type ScriptProgress = { done: number; total: number; message: string };
type EnvironmentState = { installed: boolean; revision: string | null; kind: string | null; needsRecovery: boolean; clientKind?: ClientKind | null };
type ApiResponse = { status: number; contentType: string; bodyBase64: string };
type LocalCardImage = { contentType: string; bodyBase64: string };
type SaveOutcome = { filename: string; savedPath: string; launchError: string | null; replayStart?: number | null; launched?: boolean };
type DesktopUpdate = { currentVersion: string; latestVersion: string | null; updateAvailable: boolean; downloadUrl: string | null; status?: string; checkedAt?: number | null; retryAt?: number | null; error?: string | null };
type PageUpdate = { status: string; currentVersion: string; pendingVersion?: string | null; updateAvailable?: boolean; error?: string | null };
type DesktopBridge = {
  cardImages(cardId: number): Promise<LocalCardImage[]>;
  saveCsv(filename: string, contents: string): Promise<string | null>;
  saveXlsx(filename: string, bytes: Uint8Array): Promise<string | null>;
  settings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<Settings>;
  resetSettings(): Promise<Settings>;
  setLanguage(language: Language): void;
  regular(): Promise<void>;
  ladder(): Promise<void>;
  deckEditor(): Promise<void>;
  replayList(): Promise<void>;
  joinRoom(room: Record<string, unknown>): Promise<void>;
  watchRoom(room: Record<string, unknown>): Promise<void>;
  scriptState(): Promise<ScriptState>;
  /** environmentId: an environment id, "latest", or omitted to keep the saved choice. */
  updateScripts(overwriteConflicts: boolean, environmentId?: string): Promise<ScriptResult>;
  /** null until 706-meta/versions.json exists on master. */
  scriptEnvironments(): Promise<EnvironmentList | null>;
  restoreScripts(): Promise<ScriptResult>;
  clientKind?(): Promise<ClientKind | null>;
  environmentState(): Promise<EnvironmentState>;
  installEnvironment(): Promise<EnvironmentState>;
  restoreEnvironment(): Promise<EnvironmentState>;
  checkDesktopUpdate(): Promise<DesktopUpdate>;
  pageUpdateStatus(): Promise<PageUpdate>;
  checkPageUpdate(): Promise<PageUpdate>;
  recoverBuiltinPages(): Promise<PageUpdate>;
  openUpdateDownload(url?: string): Promise<void>;
  onScriptProgress(callback: (progress: ScriptProgress) => void): void;
};

declare global {
  interface Window {
    SrvproDesktop: DesktopBridge;
    desktopRegular(): void;
    desktopLadder(): void;
    desktopUpdateScripts(): void;
    doSearch?(): void;
    queryMyStats?(account: {username: string; password: string}): void;
    __TAURI_INTERNALS__?: unknown;
  }
}

const languages: Language[] = ['zh', 'ja', 'en', 'ko'];
const messages: Record<Language, Record<string, string>> = {
  zh: {
    copied: '已复制：',
    savedDeck: '卡组已保存并在游戏中打开', savedReplay: '录像已保存并在游戏中播放',
    savedNotOpened: '文件已保存，但游戏未能启动', retryOpen: '重试打开',
    envPrompt: '这份录像开局时，服务器的规则版本是 {target}；你本地装的旧裁定脚本是 {installed}。版本不同可能导致录像播放出错。', envSwitchPlay: '切换后播放', envPlayAnyway: '直接播放', envCancel: '取消', envDontAsk: '以后不再提示（可在设置中重新打开）', envSwitching: '正在切换规则版本…', envSwitchFailed: '规则版本切换失败，未启动游戏', envRateLimited: 'GitHub 暂时限制了访问次数（同一网络每小时 60 次），可在 {time} 之后重试。', envConflict: '本地脚本有改动，未切换也未启动。请到设置页处理后再试', envTableUnreadable: '读不到规则版本表，按当前脚本直接播放', envNoTime: '录像里没有开局时间，判断不了规则版本，按当前脚本直接播放', envSavedOnly: '已保存录像，未启动游戏', envUnknownInstalled: '未知',
    failed: '操作失败', setName: '请先在设置中填写游戏昵称', openDeck: '保存并编辑',
    openReplay: '保存并播放', update: '更新旧裁定脚本', checking: '正在处理……',
    roomGone: '房间已关闭或状态已变化，请刷新后重试', roomLocked: '该房间暂不能直接加入或观战',
    roomPasswordTitle: '输入房间密码', roomPasswordPrompt: '密码仅用于本次进入房间，不会保存。',
    roomPasswordSubmit: '加入房间', roomPasswordWatch: '观战', cancel: '取消', invalidRoomPassword: '密码不能为空，也不能包含 $ 或换行；房名和密码合计不能超过 160 字节'
  },
  ja: {
    copied: 'コピーしました：',
    savedDeck: 'デッキを保存してゲームで開きました', savedReplay: 'リプレイを保存してゲームで再生しました',
    savedNotOpened: 'ファイルは保存されましたが、ゲームを起動できませんでした', retryOpen: 'もう一度開く',
    envPrompt: 'このリプレイの開始時、サーバーのルールバージョンは {target} でした。手元の旧裁定スクリプトは {installed} です。バージョンが違うと正しく再生できない場合があります。', envSwitchPlay: '切り替えて再生', envPlayAnyway: 'そのまま再生', envCancel: 'キャンセル', envDontAsk: '今後は確認しない（設定で戻せます）', envSwitching: 'ルールバージョンを切り替え中…', envSwitchFailed: 'ルールバージョンを切り替えられなかったため、ゲームを起動していません', envRateLimited: 'GitHub のアクセス回数制限（同じネットワークで 1 時間 60 回）に達しました。{time} 以降に再試行してください。', envConflict: '手元のスクリプトが変更されているため、切り替えも起動もしていません。設定画面で対処してから再試行してください', envTableUnreadable: 'ルールバージョン一覧を読み込めないため、現在のスクリプトで再生します', envNoTime: 'リプレイに開始時刻がなくバージョンを判断できないため、現在のスクリプトで再生します', envSavedOnly: 'リプレイを保存しました。ゲームは起動していません', envUnknownInstalled: '不明',
    failed: '失敗', setName: '設定でゲーム名を入力してください', openDeck: '保存して編集',
    openReplay: '保存して再生', update: '旧裁定を更新', checking: '処理中…',
    roomGone: 'ルームが終了または変更されました。更新してください', roomLocked: 'このルームには直接参加・観戦できません',
    roomPasswordTitle: 'ルームのパスワード', roomPasswordPrompt: 'パスワードは今回のみ使用し、保存しません。',
    roomPasswordSubmit: '参加する', roomPasswordWatch: '観戦する', cancel: 'キャンセル', invalidRoomPassword: 'パスワードは必須です。$ や改行は使用できません。ルーム名と合わせて 160 バイト以内にしてください'
  },
  en: {
    copied: 'Copied: ',
    savedDeck: 'Deck saved and opened in the game', savedReplay: 'Replay saved and opened in the game',
    savedNotOpened: 'File saved, but the game could not start', retryOpen: 'Retry opening',
    envPrompt: 'When this replay started, the server used rule version {target}; your installed old-ruling scripts are {installed}. A different version may make the replay play incorrectly.', envSwitchPlay: 'Switch and play', envPlayAnyway: 'Play anyway', envCancel: 'Cancel', envDontAsk: "Don't ask again (can be turned back on in Settings)", envSwitching: 'Switching rule version…', envSwitchFailed: 'Could not switch the rule version; the game was not started', envRateLimited: 'GitHub has temporarily limited requests (60 an hour per network). Try again after {time}.', envConflict: 'Local scripts were changed, so nothing was switched or started. Resolve it in Settings and try again', envTableUnreadable: 'Could not read the rule version list; playing with the current scripts', envNoTime: 'The replay has no start time, so its rule version is unknown; playing with the current scripts', envSavedOnly: 'Replay saved; the game was not started', envUnknownInstalled: 'unknown',
    failed: 'Operation failed', setName: 'Set your game name in Settings first', openDeck: 'Save and edit',
    openReplay: 'Save and play', update: 'Update old ruling scripts', checking: 'Working…',
    roomGone: 'The room closed or changed. Refresh and try again', roomLocked: 'This room cannot be joined or watched directly',
    roomPasswordTitle: 'Room password', roomPasswordPrompt: 'Used only for this room action; it will not be saved.',
    roomPasswordSubmit: 'Join room', roomPasswordWatch: 'Watch game', cancel: 'Cancel', invalidRoomPassword: 'Enter a password without $ or line breaks; room name and password must fit within 160 bytes'
  },
  ko: {
    copied: '복사됨: ',
    savedDeck: '덱을 저장하고 게임에서 열었습니다', savedReplay: '리플레이를 저장하고 게임에서 재생했습니다',
    savedNotOpened: '파일은 저장했지만 게임을 실행하지 못했습니다', retryOpen: '다시 열기',
    envPrompt: '이 리플레이가 시작될 때 서버 규칙 버전은 {target}이었습니다. 설치된 옛 재정 스크립트는 {installed}입니다. 버전이 다르면 리플레이가 제대로 재생되지 않을 수 있습니다.', envSwitchPlay: '전환 후 재생', envPlayAnyway: '그대로 재생', envCancel: '취소', envDontAsk: '다시 묻지 않기(설정에서 다시 켤 수 있음)', envSwitching: '규칙 버전 전환 중…', envSwitchFailed: '규칙 버전을 전환하지 못해 게임을 실행하지 않았습니다', envRateLimited: 'GitHub 요청 횟수 제한(같은 네트워크에서 시간당 60회)에 걸렸습니다. {time} 이후에 다시 시도하세요.', envConflict: '로컬 스크립트가 바뀌어 전환도 실행도 하지 않았습니다. 설정에서 처리한 뒤 다시 시도하세요', envTableUnreadable: '규칙 버전 목록을 읽지 못해 현재 스크립트로 재생합니다', envNoTime: '리플레이에 시작 시각이 없어 규칙 버전을 알 수 없으므로 현재 스크립트로 재생합니다', envSavedOnly: '리플레이를 저장했습니다. 게임은 실행하지 않았습니다', envUnknownInstalled: '알 수 없음',
    failed: '작업 실패', setName: '설정에서 게임 이름을 입력하세요', openDeck: '저장 후 편집',
    openReplay: '저장 후 재생', update: '옛 재정 스크립트 업데이트', checking: '처리 중…',
    roomGone: '방이 종료되었거나 상태가 변경되었습니다. 새로고침하세요', roomLocked: '이 방은 직접 참가하거나 관전할 수 없습니다',
    roomPasswordTitle: '방 비밀번호 입력', roomPasswordPrompt: '이번 입장에만 사용하며 저장하지 않습니다.',
    roomPasswordSubmit: '방 참가', roomPasswordWatch: '관전하기', cancel: '취소', invalidRoomPassword: '비밀번호를 입력하세요. $ 또는 줄바꿈은 사용할 수 없으며 방 이름과 합쳐 160바이트 이하여야 합니다'
  }
};

function currentLanguage(): Language {
  const value = new URLSearchParams(location.search).get('L');
  if (languages.includes(value as Language)) return value as Language;
  let stored: string | null = null;
  try { stored = localStorage.getItem('srvprotianti.language'); } catch { /* Native settings remain authoritative without browser storage. */ }
  return languages.includes(stored as Language) ? stored as Language : 'zh';
}
function writeLanguagePreference(language: Language) {
  try { localStorage.setItem('srvprotianti.language', language); } catch { /* Persist through the native command below. */ }
}
function msg(key: string): string {
  return messages[currentLanguage()][key] || messages.zh[key] || key;
}
function toast(message: string, error = false, action?: { label: string; onClick: () => void }) {
  const mount = () => {
    let element = document.getElementById('desktop-toast');
    if (!element) {
      element = document.createElement('div');
      element.id = 'desktop-toast';
      element.setAttribute('role', 'status');
      element.style.cssText = 'position:fixed;bottom:20px;right:20px;z-index:10000;max-width:440px;padding:12px 16px;border-radius:6px;background:#244b68;color:#fff;box-shadow:0 4px 18px #0008;white-space:pre-wrap';
      document.body.appendChild(element);
    }
    element.textContent = message;
    element.style.background = error ? '#813e3e' : '#244b68';
    const toastId = String(Date.now()) + Math.random();
    element.dataset.toastId = toastId;
    if (action) {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = action.label;
      button.style.cssText = 'display:block;margin-top:8px;padding:6px 10px;cursor:pointer';
      button.onclick = action.onClick;
      element.appendChild(button);
    }
    window.setTimeout(() => { if (element?.dataset.toastId === toastId) element.textContent = ''; }, action ? 30000 : 7000);
  };
  if (document.body) mount();
  else document.addEventListener('DOMContentLoaded', mount, { once: true });
}

const tauriAvailable = Boolean(window.__TAURI_INTERNALS__);
const browserFetch = window.fetch.bind(window);
const defaultSettings: Settings = {
  player: { launchName: '' },
  server: { gameHost: '121.4.34.71', gamePort: 7911, apiBaseUrl: 'http://121.4.34.71:7922' },
  game: { executable: 'ygopro.exe' },
  ui: { language: 'zh' }
};
let cachedSettings: Settings | null = null;
let pendingLanguageWrite: Promise<unknown> = Promise.resolve();
const settingsPromise = tauriAvailable
  ? invoke<Settings>('get_settings').then(value => {
      cachedSettings = value;
      if (!new URLSearchParams(location.search).has('L') &&
          !['jp', 'en', 'kr'].some(key => new URLSearchParams(location.search).has(key)) &&
          value.ui.language !== currentLanguage()) {
        writeLanguagePreference(value.ui.language);
        const url = new URL(location.href);
        if (value.ui.language !== 'zh') url.searchParams.set('L', value.ui.language);
        if (initialSelfQuery) url.searchParams.set('self', '1');
        location.replace(url.pathname + url.search + url.hash);
      }
      updateIntroButtons();
      return value;
    })
  : Promise.resolve(defaultSettings);

try {
  const params = new URLSearchParams(location.search);
  if (!params.has('L') && !['jp', 'en', 'kr'].some(key => params.has(key))) {
    const saved = localStorage.getItem('srvprotianti.language');
    if (saved && saved !== 'zh' && languages.includes(saved as Language)) {
      params.set('L', saved);
      history.replaceState(null, '', location.pathname + '?' + params + location.hash);
    }
  }
} catch { /* local storage may be unavailable; the page defaults to Chinese */ }

function bytesFromBase64(value: string): Uint8Array<ArrayBuffer> {
  const binary = atob(value);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index++) bytes[index] = binary.charCodeAt(index);
  return bytes;
}
function base64FromBytes(bytes: Uint8Array): string {
  let binary = '';
  for (let index = 0; index < bytes.length; index += 8192) {
    binary += String.fromCharCode(...bytes.subarray(index, index + 8192));
  }
  return btoa(binary);
}

async function apiFetch(input: RequestInfo | URL, init?: RequestInit): Promise<Response> {
  const url = new URL(input instanceof Request ? input.url : String(input), location.href);
  const isApi = url.origin === location.origin &&
    (url.pathname.startsWith('/api/') || url.pathname.startsWith('/example_decks/'));
  if (!isApi || !tauriAvailable) return browserFetch(input, init);
  await settingsPromise;
  const method = (init?.method || (input instanceof Request ? input.method : 'GET')).toUpperCase();
  const body = typeof init?.body === 'string' ? init.body : '';
  const result = await invoke<ApiResponse>('api_request', {
    route: url.pathname + url.search,
    method,
    body
  });
  const responseBody = [204, 205, 304].includes(result.status)
    ? null
    : bytesFromBase64(result.bodyBase64);
  return new Response(responseBody, {
    status: result.status,
    headers: { 'content-type': result.contentType }
  });
}
window.fetch = apiFetch;

const objectUrls = new Map<string, Blob>();
const nativeCreateObjectURL = URL.createObjectURL.bind(URL);
const nativeRevokeObjectURL = URL.revokeObjectURL.bind(URL);
URL.createObjectURL = (object: Blob | MediaSource) => {
  const url = nativeCreateObjectURL(object);
  if (object instanceof Blob) objectUrls.set(url, object);
  return url;
};
URL.revokeObjectURL = (url: string) => {
  nativeRevokeObjectURL(url);
  queueMicrotask(() => objectUrls.delete(url));
};

const busyAnchors = new WeakSet<HTMLAnchorElement>();
// Consume this before shared page scripts run, so only the Rust account source
// can satisfy an explicit self query in the desktop program.
const initialSelfQuery = /\/(ladder|player-stats)\.html$/.test(location.pathname) &&
  new URLSearchParams(location.search).get('self') === '1';
if (initialSelfQuery) {
  const url = new URL(location.href);
  url.searchParams.delete('self');
  history.replaceState(null, '', url.pathname + url.search + url.hash);
}

async function queryNativeSelf(kind: 'ranking' | 'stats'): Promise<void> {
  try {
    const settings = cachedSettings || await settingsPromise;
    const raw = settings.player.launchName.trim(), separator = raw.indexOf('$');
    const username = (separator < 0 ? raw : raw.slice(0, separator)).trim();
    const password = separator < 0 ? '' : raw.slice(separator + 1);
    if (!username) { toast(msg('setName'), true); return; }
    const target = kind === 'ranking' ? '/ladder.html' : '/player-stats.html';
    if (location.pathname !== target) {
      const url = new URL(target, location.href);
      url.searchParams.set('self', '1');
      if (currentLanguage() !== 'zh') url.searchParams.set('L', currentLanguage());
      location.href = url.pathname + url.search;
    } else if (kind === 'ranking') {
      const input = document.getElementById('searchInput') as HTMLInputElement | null;
      if (input && window.doSearch) { input.value = username; window.doSearch(); }
    } else if (window.queryMyStats) window.queryMyStats({ username, password });
  } catch { toast(msg('setName'), true); }
}

async function openNativeRoomByName(name: string, kind: 'join' | 'watch'): Promise<void> {
  try {
    const response = await apiFetch('/api/public/rooms?t=' + Date.now());
    if (!response.ok) throw new Error(msg('roomGone'));
    const rooms = (await response.json()).rooms as Record<string, unknown>[];
    const room = rooms.find(item => typeof item.roomname === 'string' && item.roomname.split('$')[0] === name &&
      (kind === 'join' ? item.istart === 'wait' : /^Duel:\d+ (?:Turn:\d+|Siding)$/.test(String(item.istart))));
    if (!room) throw new Error(msg('roomGone'));
    await (kind === 'join' ? window.SrvproDesktop.joinRoom(room) : window.SrvproDesktop.watchRoom(room));
  } catch (error) { toast(msg('failed') + ': ' + String(error), true); }
}

document.addEventListener('click', event => {
  const target = event.target instanceof Element ? event.target : null;
  const control = target?.closest<HTMLElement>('[data-client-intent],[data-site-settings],[data-query-self],[data-native-room-action]');
  if (!control) return;
  event.preventDefault();
  event.stopImmediatePropagation();
  if (control.hasAttribute('data-site-settings')) {
    location.href = '/settings.html' + (currentLanguage() === 'zh' ? '' : '?L=' + currentLanguage());
    return;
  }
  if (control.hasAttribute('data-query-self')) {
    void queryNativeSelf(control.dataset.querySelf === 'ranking' ? 'ranking' : 'stats');
    return;
  }
  const intent = control.dataset.clientIntent;
  // The rooms page links waiting rooms as intent "regular" with a room; join that room
  // natively instead of only starting the game.
  const roomJoin = intent === 'regular' && Boolean(control.dataset.clientRoom);
  if (intent === 'spectate' || roomJoin || control.dataset.nativeRoomAction) {
    const name = control.dataset.clientRoom || control.closest<HTMLElement>('tr[data-room-name]')?.dataset.roomName;
    if (name) void openNativeRoomByName(name, intent === 'spectate' || control.dataset.nativeRoomAction === 'watch' ? 'watch' : 'join');
    return;
  }
  const native = window.SrvproDesktop;
  if (intent === 'ladder') void native.ladder();
  else if (intent === 'home' || intent === 'regular') void native.regular();
  else if (intent === 'deck-editor') void native.deckEditor();
  else if (intent === 'replay-list') void native.replayList();
}, true);
function downloadName(anchor: HTMLAnchorElement): string {
  if (anchor.download) return anchor.download;
  const url = new URL(anchor.href, location.href);
  if (url.pathname === '/api/ladder/deck-template') return url.searchParams.get('filename') || '';
  return decodeURIComponent(url.pathname.split('/').pop() || '');
}
function downloadKind(anchor: HTMLAnchorElement): 'deck' | 'replay' | null {
  if (!anchor.hasAttribute('download')) return null;
  const filename = downloadName(anchor);
  if (/\.ydk$/i.test(filename)) return 'deck';
  if (/\.yrp$/i.test(filename)) return 'replay';
  return null;
}
/** Environment in effect at a replay's start: the last one starting at or before it. */
function environmentAt(start: number, list: RuleEnvironment[]): string {
  let id = list[0].id;
  for (const e of list) if (e.effectiveFromUnix === null || e.effectiveFromUnix <= start) id = e.id;
  return id;
}
/** What is installed: the recorded id, else a unique 706-subtree match, else unknown. */
function installedEnvironment(state: ScriptState, list: RuleEnvironment[]): string | null {
  if (state.installedEnvironment) return state.installedEnvironment;
  const same = list.filter(e => state.tree && e.specials.tree706 === state.tree);
  return same.length === 1 ? same[0].id : null;
}
const backupMessages = {
  zh: { title: '确认旧脚本备份的用途', text: '以下覆盖脚本已不在目标规则版本中，但旧安装记录无法证明备份的来源。请逐项选择：如果是以前手动复制的 706 脚本，移除覆盖；如果是你自己的脚本，恢复原文件。备份始终保留。取消不会应用本次更新。', choose: '请选择处理方式', drop: '移除覆盖，跟随目标规则版本', restore: '恢复我的原始文件', apply: '按所选方式继续更新', cancel: '取消更新', unavailable: '备份确认信息已变化，请重新检查更新。' },
  ja: { title: '古いスクリプトのバックアップを確認', text: '次の上書きスクリプトは対象のルールバージョンにはありませんが、古いインストール記録からバックアップの由来を確認できません。以前手動でコピーした 706 スクリプトなら上書きを削除し、ご自身のスクリプトなら元のファイルを復元してください。バックアップは常に保持します。キャンセルすると今回の更新は適用しません。', choose: '処理方法を選択', drop: '上書きを削除して対象ルールに従う', restore: '自分の元のファイルを復元', apply: '選択した方法で更新を続行', cancel: '更新をキャンセル', unavailable: 'バックアップの確認情報が変わりました。更新を再確認してください。' },
  en: { title: 'Identify old script backups', text: 'These overrides are absent from the target rule version, and old install records cannot establish where their backups came from. Choose for each file: remove the override if it was a manually copied 706 script, or restore the original if it was your own script. Backups are always kept. Cancelling will not apply this update.', choose: 'Choose an action', drop: 'Remove override and follow the target rules', restore: 'Restore my original file', apply: 'Continue with these choices', cancel: 'Cancel update', unavailable: 'Backup confirmation details changed. Check for updates again.' },
  ko: { title: '이전 스크립트 백업 확인', text: '다음 덮어쓰기 스크립트는 대상 규칙 버전에 없지만, 이전 설치 기록으로 백업의 출처를 확인할 수 없습니다. 직접 복사한 706 스크립트라면 덮어쓰기를 제거하고, 본인의 스크립트라면 원본 파일을 복원하세요. 백업은 항상 보관합니다. 취소하면 이번 업데이트를 적용하지 않습니다.', choose: '처리 방법 선택', drop: '덮어쓰기를 제거하고 대상 규칙 따르기', restore: '내 원본 파일 복원', apply: '선택한 방법으로 업데이트 계속', cancel: '업데이트 취소', unavailable: '백업 확인 정보가 변경되었습니다. 업데이트를 다시 확인하세요.' }
};
function askScriptBackups(requests: BackupRequest[]): Promise<Record<string, BackupDecision> | null> {
  const t = backupMessages[currentLanguage()];
  return new Promise(resolve => {
    const dialog = document.createElement('dialog');
    dialog.id = 'desktop-backup-prompt';
    dialog.setAttribute('aria-labelledby', 'desktop-backup-title');
    dialog.setAttribute('aria-describedby', 'desktop-backup-text');
    dialog.style.cssText = 'max-width:min(620px,92vw);max-height:85vh;overflow:auto;padding:20px;border:1px solid #556;border-radius:10px;background:#1d2230;color:#eef;font:14px/1.6 system-ui,sans-serif';
    const title = document.createElement('h2');
    title.id = 'desktop-backup-title'; title.textContent = t.title;
    const text = document.createElement('p');
    text.id = 'desktop-backup-text'; text.textContent = t.text;
    dialog.append(title, text);
    const selections: HTMLSelectElement[] = [];
    const apply = document.createElement('button');
    apply.type = 'button'; apply.dataset.action = 'apply'; apply.textContent = t.apply; apply.disabled = true;
    for (const request of requests) {
      const label = document.createElement('label');
      label.style.cssText = 'display:block;margin:14px 0;overflow-wrap:anywhere';
      const name = document.createElement('span'); name.textContent = request.path;
      const select = document.createElement('select');
      select.style.cssText = 'display:block;max-width:100%;margin-top:4px';
      for (const [value, text] of [['', t.choose], ['drop', t.drop], ['restore', t.restore]]) {
        const option = document.createElement('option'); option.value = value; option.textContent = text; select.append(option);
      }
      select.onchange = () => { apply.disabled = selections.some(item => !item.value); };
      selections.push(select); label.append(name, select); dialog.append(label);
    }
    const done = (result: Record<string, BackupDecision> | null) => {
      dialog.close(); dialog.remove(); resolve(result);
    };
    apply.onclick = () => {
      if (selections.some(select => !select.value)) return;
      done(Object.fromEntries(requests.map((request, i) => [request.path, { token: request.token, action: selections[i].value as BackupDecision['action'] }])));
    };
    const cancel = document.createElement('button');
    cancel.type = 'button'; cancel.dataset.action = 'cancel'; cancel.textContent = t.cancel; cancel.onclick = () => done(null);
    const row = document.createElement('div'); row.style.cssText = 'display:flex;flex-wrap:wrap;gap:8px;justify-content:flex-end';
    row.append(cancel, apply); dialog.append(row);
    dialog.addEventListener('cancel', event => { event.preventDefault(); done(null); });
    document.body.append(dialog); dialog.showModal(); cancel.focus();
  });
}
async function updateScripts(overwriteConflicts: boolean, environmentId?: string): Promise<ScriptResult> {
  const args = { overwriteConflicts, environmentId, allowBackupConfirmation: true };
  let result = await invoke<ScriptResult>('update_scripts', args);
  if (result.status === 'backup_confirmation') {
    const requests = result.backupRequests;
    if (!requests?.length) throw new Error(backupMessages[currentLanguage()].unavailable);
    const backupDecisions = await askScriptBackups(requests);
    if (!backupDecisions) return { status: 'cancelled', files: [] };
    result = await invoke<ScriptResult>('update_scripts', { ...args, backupDecisions });
  }
  if (!['current', 'updated', 'conflict'].includes(result.status)) throw new Error(backupMessages[currentLanguage()].unavailable);
  return result;
}
function askEnvironment(target: string, installed: string): Promise<{ action: 'switch' | 'play' | 'cancel'; dontAsk: boolean }> {
  return new Promise(resolve => {
    const dialog = document.createElement('dialog');
    dialog.id = 'desktop-environment-prompt';
    dialog.setAttribute('aria-labelledby', 'desktop-environment-text');
    dialog.style.cssText = 'max-width:min(520px,92vw);padding:20px;border:1px solid #556;border-radius:10px;background:#1d2230;color:#eef;font:14px/1.6 system-ui,sans-serif';
    const text = document.createElement('p');
    text.id = 'desktop-environment-text';
    text.textContent = msg('envPrompt').replace('{target}', target).replace('{installed}', installed);
    const box = document.createElement('label');
    box.style.cssText = 'display:flex;gap:6px;align-items:center;margin:12px 0';
    const check = document.createElement('input');
    check.type = 'checkbox';
    box.append(check, document.createTextNode(msg('envDontAsk')));
    const row = document.createElement('div');
    row.style.cssText = 'display:flex;flex-wrap:wrap;gap:8px;justify-content:flex-end';
    const done = (action: 'switch' | 'play' | 'cancel') => {
      dialog.close();
      dialog.remove();
      resolve({ action, dontAsk: check.checked });
    };
    for (const [action, key] of [['switch', 'envSwitchPlay'], ['play', 'envPlayAnyway'], ['cancel', 'envCancel']] as const) {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = msg(key);
      button.dataset.action = action;
      button.onclick = () => done(action);
      row.append(button);
    }
    dialog.addEventListener('cancel', event => { event.preventDefault(); done('cancel'); });
    dialog.append(text, box, row);
    document.body.append(dialog);
    dialog.showModal();
  });
}
/**
 * Decides whether a saved site replay may start now (plan 02 §4.2). Every outcome is
 * told to the player; a failed switch never launches silently.
 */
type EnvironmentDecision = { action: 'play' | 'cancel' | 'stop'; note?: string };
async function checkReplayEnvironment(start: number | null): Promise<EnvironmentDecision> {
  const settings = await invoke<Settings>('get_settings');
  if (settings.ui.replayEnvironmentPrompt === false) return { action: 'play' };
  let list: EnvironmentList | null;
  try {
    list = await invoke<EnvironmentList | null>('script_environments');
  } catch {
    // The reason goes into the final message so a later toast cannot hide it.
    return { action: 'play', note: msg('envTableUnreadable') };
  }
  if (!list) return { action: 'play' }; // No table published yet: nothing to compare.
  if (!start) return { action: 'play', note: msg('envNoTime') };
  const target = environmentAt(start, list.environments);
  const state = await invoke<ScriptState>('script_state');
  const installed = installedEnvironment(state, list.environments);
  if (installed === target) return { action: 'play' };
  const answer = await askEnvironment(target, installed ?? msg('envUnknownInstalled'));
  if (answer.dontAsk) {
    const next = structuredClone(settings);
    next.ui.replayEnvironmentPrompt = false;
    await invoke('save_settings', { settings: next }).catch(() => {});
  }
  if (answer.action !== 'switch') return { action: answer.action };
  toast(msg('envSwitching'));
  try {
    const result = await updateScripts(false, target);
    if (result.status === 'cancelled') return { action: 'cancel' };
    if (result.status === 'conflict') {
      toast(msg('envConflict') + '\n' + result.files.join('\n'), true);
      return { action: 'stop' };
    }
  } catch (error) {
    // Includes "close the game first": the updater refuses while the game runs.
    const detail = String(error);
    const reset = /SCRIPT_HTTP:(?:403|429):.*; reset=(\d+)/.exec(detail);
    const time = reset && new Date(Number(reset[1]) * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    toast(msg('envSwitchFailed') + ': ' + (time ? msg('envRateLimited').replace('{time}', time) + '\n' : '') + detail, true);
    return { action: 'stop' };
  }
  return { action: 'play' };
}

async function handleDownload(anchor: HTMLAnchorElement): Promise<void> {
  const kind = downloadKind(anchor);
  if (!kind || busyAnchors.has(anchor)) return;
  busyAnchors.add(anchor);
  const priorText = anchor.textContent || '';
  anchor.setAttribute('aria-busy', 'true');
  try {
    if (!tauriAvailable) throw new Error('Open this page in the desktop program');
    let bytesBase64: string | null = null;
    let route: string | null = null;
    if (anchor.href.startsWith('blob:')) {
      const blob = objectUrls.get(anchor.href);
      if (!blob) throw new Error('Download data is unavailable');
      bytesBase64 = base64FromBytes(new Uint8Array(await blob.arrayBuffer()));
    } else {
      const url = new URL(anchor.href, location.href);
      if (url.origin !== location.origin) throw new Error('Download origin is invalid');
      route = url.pathname + url.search;
    }
    anchor.textContent = msg('checking');
    await pendingLanguageWrite;
    // Replays are saved first and launched only after the rule environment check, so
    // the prompt always comes before the game starts (plan 02 §4.2). Decks keep
    // save-then-launch.
    const outcome = await invoke<SaveOutcome>('save_and_open', {
      kind,
      filename: downloadName(anchor),
      route,
      bytesBase64,
      launch: kind !== 'replay'
    });
    let note = '';
    if (kind === 'replay' && outcome.launched === false) {
      const decision = await checkReplayEnvironment(outcome.replayStart ?? null);
      if (decision.action !== 'play') {
        // 'stop' was already reported (switch failed, conflict, game running).
        if (decision.action === 'cancel') toast(msg('envSavedOnly') + ': ' + outcome.savedPath);
        return;
      }
      note = decision.note ? '\n' + decision.note : '';
      await pendingLanguageWrite;
      outcome.launchError = await invoke('open_saved', { kind, filename: outcome.filename })
        .then(() => null, error => String(error));
    }
    if (outcome.launchError) {
      toast(msg('savedNotOpened') + ': ' + outcome.savedPath + '\n' + outcome.launchError, true, {
        label: msg('retryOpen'),
        onClick: () => {
          void pendingLanguageWrite.then(() => invoke('open_saved', { kind, filename: outcome.filename }))
            .then(() => toast(msg(kind === 'deck' ? 'savedDeck' : 'savedReplay')))
            .catch(error => toast(msg('savedNotOpened') + ': ' + outcome.savedPath + '\n' + String(error), true));
        }
      });
    } else {
      toast(msg(kind === 'deck' ? 'savedDeck' : 'savedReplay') + note);
    }
  } catch (error) {
    toast(msg('failed') + ': ' + String(error), true);
  } finally {
    anchor.textContent = priorText;
    anchor.removeAttribute('aria-busy');
    busyAnchors.delete(anchor);
  }
}
const nativeAnchorClick = HTMLAnchorElement.prototype.click;
HTMLAnchorElement.prototype.click = function () {
  if (downloadKind(this)) { void handleDownload(this); return; }
  nativeAnchorClick.call(this);
};
document.addEventListener('click', event => {
  const target = event.target;
  const anchor = target instanceof Element ? target.closest('a') : null;
  if (!(anchor instanceof HTMLAnchorElement)) return;
  if (downloadKind(anchor)) {
    event.preventDefault();
    event.stopPropagation();
    void handleDownload(anchor);
    return;
  }
  if (anchor.href.startsWith('https://github.com/301zrg/specials/tree/master/706')) {
    event.preventDefault();
    window.desktopUpdateScripts();
    return;
  }
  if (/^https?:/.test(anchor.protocol) && anchor.origin !== location.origin && tauriAvailable) {
    event.preventDefault();
    void invoke('open_external', { url: anchor.href }).catch(error => toast(String(error), true));
  }
}, true);

function updateIntroButtons() {
  if (location.pathname !== '/intro.html' || !cachedSettings) return;
  const labels: Record<string, string> = {
    host: cachedSettings.server.gameHost,
    port: String(cachedSettings.server.gamePort),
    address: cachedSettings.server.gameHost + ':' + cachedSettings.server.gamePort,
    password: 'TT'
  };
  document.querySelectorAll<HTMLButtonElement>('button[data-copy-connection]').forEach(button => {
    const label = labels[button.dataset.copyConnection || ''];
    if (label && button.textContent !== label) button.textContent = label;
  });
  document.getElementById('updateScriptsShortcut')?.setAttribute('title', msg('update'));
}
function updateDownloadLabels() {
  document.querySelectorAll<HTMLAnchorElement>('a[download]').forEach(anchor => {
    const kind = downloadKind(anchor);
    if (!kind) return;
    anchor.title = msg(kind === 'deck' ? 'openDeck' : 'openReplay');
    if (/^(下载|Download|DL|リプレイDL|다운로드)$/i.test((anchor.textContent || '').trim())) {
      const label = msg(kind === 'deck' ? 'openDeck' : 'openReplay');
      if (anchor.textContent !== label) anchor.textContent = label;
    }
  });
  const shortcut = document.getElementById('updateScriptsShortcut');
  if (shortcut && shortcut.textContent !== msg('update')) shortcut.textContent = msg('update');
}

function updatePlatformControls() {
  const settingsLabels = {zh: '设置', ja: '設定', en: 'Settings', ko: '설정'};
  const nav = document.querySelector('[data-site-shell] nav');
  if (nav && !nav.querySelector('[data-desktop-settings]')) {
    const link = document.createElement('a');
    link.dataset.desktopSettings = '';
    link.href = '/settings.html' + (currentLanguage() === 'zh' ? '' : '?L=' + currentLanguage());
    link.textContent = settingsLabels[currentLanguage()];
    if (location.pathname === '/settings.html') {link.className = 'active'; link.setAttribute('aria-current', 'page');}
    nav.appendChild(link);
  }
  document.querySelectorAll<HTMLElement>('tr[data-room-name]').forEach(row => {
    const waiting = row.dataset.roomState === 'wait';
    const watch = /^Duel:\d+ (?:Turn:\d+|Siding)$/.test(row.dataset.roomState || '');
    // A site link for the same action already does it natively (click handler above).
    const siteJoin = row.querySelector('[data-client-intent="regular"][data-client-room]');
    if ((waiting && row.dataset.roomType !== 'ladder_match' && !siteJoin) || (watch && !row.querySelector('[data-client-intent="spectate"]'))) {
      if (row.querySelector('[data-native-room-action]')) return;
      const button = document.createElement('button'); button.type = 'button';
      button.className = 'desktop-room-action'; button.dataset.nativeRoomAction = waiting ? 'join' : 'watch';
      button.textContent = msg(waiting ? 'roomPasswordSubmit' : 'roomPasswordWatch');
      row.firstElementChild?.appendChild(button);
    }
  });
}
document.addEventListener('DOMContentLoaded', () => {
  updateIntroButtons();
  updateDownloadLabels();
  updatePlatformControls();
  if (initialSelfQuery) void queryNativeSelf(location.pathname === '/ladder.html' ? 'ranking' : 'stats');
  document.getElementById('updateScriptsShortcut')?.addEventListener('click', () => window.desktopUpdateScripts());
  const observer = new MutationObserver(() => { updateIntroButtons(); updateDownloadLabels(); updatePlatformControls(); });
  observer.observe(document.body, { childList: true, subtree: true });
});
document.addEventListener('srvpro-language-change', () => {
  // Chinese drops ?L= from the URL, so currentLanguage() would fall back to the previous
  // stored language and save it again. Take the language the page shell just applied.
  const shown = (window as unknown as { SrvproWeb?: { getLanguage?: () => string } }).SrvproWeb?.getLanguage?.();
  window.SrvproDesktop.setLanguage(languages.includes(shown as Language) ? shown as Language : currentLanguage());
  updatePlatformControls();
});

async function requireName(): Promise<Settings | null> {
  const settings = cachedSettings || await settingsPromise;
  if (settings.player.launchName.trim()) return settings;
  toast(msg('setName'), true);
  window.setTimeout(() => { location.href = '/settings.html#launchName'; }, 700);
  return null;
}
async function launch(kind: 'regular' | 'ladder' | 'deck-editor' | 'replay-list') {
  try {
    if ((kind === 'regular' || kind === 'ladder') && !(await requireName())) return;
    await pendingLanguageWrite;
    await invoke('launch_game', { kind, roomName: null });
  } catch (error) { toast(msg('failed') + ': ' + String(error), true); }
}

async function copyIntroValue(button: HTMLButtonElement): Promise<void> {
  try {
    const field = button.dataset.copyConnection;
    let value = button.dataset.copyValue || button.dataset.copyContent;
    if (field) {
      const settings = cachedSettings || await settingsPromise;
      const values: Record<string, string> = {
        host: settings.server.gameHost,
        port: String(settings.server.gamePort),
        address: settings.server.gameHost + ':' + settings.server.gamePort,
        password: 'TT'
      };
      value = values[field];
    }
    if (!value) throw new Error('No value to copy');
    if (tauriAvailable) await writeText(value);
    else if (navigator.clipboard?.writeText) await navigator.clipboard.writeText(value);
    else throw new Error('Clipboard is unavailable');
    toast(msg('copied') + value);
  } catch (error) {
    toast(msg('failed') + ': ' + String(error), true);
  }
}

document.addEventListener('click', event => {
  const target = event.target;
  const button = target instanceof Element ? target.closest('button') : null;
  if (!(button instanceof HTMLButtonElement) || !button.closest('[data-i18n="content1"], [data-i18n="content2"], [data-i18n="server_intro_qq"]')) return;
  if (button.hasAttribute('data-copy-connection') || button.hasAttribute('data-copy-value') || button.hasAttribute('data-copy-content')) {
    event.preventDefault();
    event.stopImmediatePropagation();
    void copyIntroValue(button);
    return;
  }
  const kind = button.dataset.desktopLaunch;
  if (kind === 'regular' || kind === 'ladder') {
    event.preventDefault();
    event.stopImmediatePropagation();
    void launch(kind);
  }
}, true);

const progressCallbacks = new Set<(progress: ScriptProgress) => void>();
if (tauriAvailable) {
  void listen<ScriptProgress>('script-progress', event => {
    for (const callback of progressCallbacks) callback(event.payload);
  });
}

function askRoomPassword(roomName: string, kind: 'join' | 'watch'): Promise<string | null> {
  return new Promise(resolve => {
    const dialog = document.createElement('dialog');
    dialog.style.cssText = 'max-width:min(420px,90vw);padding:22px;border:1px solid #47627d;border-radius:8px;background:#1d2a38;color:#dce6f0;box-shadow:0 12px 40px #0009';
    const form = document.createElement('form');
    const title = document.createElement('h2');
    title.textContent = msg('roomPasswordTitle') + '：' + roomName;
    title.style.marginTop = '0';
    const hint = document.createElement('p');
    hint.textContent = msg('roomPasswordPrompt');
    const input = document.createElement('input');
    input.type = 'password';
    input.autocomplete = 'off';
    input.setAttribute('aria-label', msg('roomPasswordTitle'));
    input.style.cssText = 'box-sizing:border-box;width:100%;padding:9px;background:#243447;color:#dce6f0;border:1px solid #47627d;border-radius:4px';
    const buttons = document.createElement('div');
    buttons.style.cssText = 'display:flex;justify-content:flex-end;gap:10px;margin-top:18px';
    const cancel = document.createElement('button');
    cancel.type = 'button';
    cancel.textContent = msg('cancel');
    const submit = document.createElement('button');
    submit.type = 'submit';
    submit.textContent = msg(kind === 'join' ? 'roomPasswordSubmit' : 'roomPasswordWatch');
    for (const button of [cancel, submit]) {
      button.style.cssText = 'padding:8px 13px;border:0;border-radius:4px;background:#2f5c86;color:white;cursor:pointer';
    }
    let selected: string | null = null;
    cancel.addEventListener('click', () => dialog.close());
    input.addEventListener('input', () => input.setCustomValidity(''));
    form.addEventListener('submit', event => {
      event.preventDefault();
      const password = input.value;
      if (!password || /[$\r\n\0]/.test(password) || new TextEncoder().encode(roomName + '$' + password).length > 160) {
        input.setCustomValidity(msg('invalidRoomPassword'));
        input.reportValidity();
        return;
      }
      selected = password;
      dialog.close();
    });
    dialog.addEventListener('close', () => {
      dialog.remove();
      resolve(selected);
    }, { once: true });
    buttons.append(cancel, submit);
    form.append(title, hint, input, buttons);
    dialog.append(form);
    document.body.append(dialog);
    dialog.showModal();
    input.focus();
  });
}

const pendingRoomActions = new Set<string>();
async function matchingRoom(room: Record<string, unknown>): Promise<Record<string, unknown> | undefined> {
  const response = await apiFetch('/api/public/rooms?t=' + Date.now());
  const list = (await response.json()).rooms as Record<string, unknown>[];
  return list.find(item =>
    String(item.roomid) === String(room.roomid) && item.roomname === room.roomname
  );
}

function checkedRoom(room: Record<string, unknown>, current: Record<string, unknown> | undefined,
                     kind: 'join' | 'watch'): string {
  if (!current) throw new Error(msg('roomGone'));
  if (typeof current.roomname !== 'string' || !current.roomname ||
      (current.needpass !== 'false' && current.needpass !== 'true') ||
      current.needpass !== room.needpass) {
    throw new Error(msg('roomLocked'));
  }
  if (kind === 'join' ? current.istart !== 'wait' :
      typeof current.istart !== 'string' || !current.istart.startsWith('Duel:')) {
    throw new Error(msg('roomGone'));
  }
  return current.roomname;
}

async function openRoom(room: Record<string, unknown>, kind: 'join' | 'watch'): Promise<void> {
  const key = kind + ':' + String(room.roomid);
  if (pendingRoomActions.has(key)) return;
  pendingRoomActions.add(key);
  try {
    if (!(await requireName())) return;
    const current = await matchingRoom(room);
    let roomName = checkedRoom(room, current, kind);
    if (current?.needpass === 'true') {
      const password = await askRoomPassword(roomName, kind);
      if (password === null) return;
      checkedRoom(room, await matchingRoom(room), kind);
      roomName += '$' + password;
    }
    await pendingLanguageWrite;
    await invoke('launch_game', { kind, roomName });
  } catch (error) {
    toast(msg('failed') + ': ' + String(error), true);
  } finally {
    pendingRoomActions.delete(key);
  }
}

window.SrvproDesktop = {
  cardImages: cardId => tauriAvailable ? invoke<LocalCardImage[]>('read_card_images', { cardId }) : Promise.resolve([]),
  saveCsv: (filename, contents) => invoke<string | null>('save_csv', { filename, contents }),
  saveXlsx: (filename, bytes) => invoke<string | null>('save_xlsx', { filename, bytesBase64: base64FromBytes(bytes) }),
  settings: async () => cachedSettings || await settingsPromise,
  async saveSettings(settings) {
    const saved = await invoke<Settings>('save_settings', { settings });
    cachedSettings = saved;
    writeLanguagePreference(saved.ui.language);
    updateIntroButtons();
    return saved;
  },
  async resetSettings() {
    const saved = await invoke<Settings>('reset_settings');
    cachedSettings = saved;
    writeLanguagePreference(saved.ui.language);
    updateIntroButtons();
    return saved;
  },
  setLanguage(language) {
    writeLanguagePreference(language);
    if (cachedSettings) cachedSettings.ui.language = language;
    if (tauriAvailable) {
      pendingLanguageWrite = pendingLanguageWrite.catch(() => {}).then(() => invoke('set_language', { language }));
      void pendingLanguageWrite.catch(error => toast(String(error), true));
    }
  },
  regular: () => launch('regular'),
  ladder: () => launch('ladder'),
  deckEditor: () => launch('deck-editor'),
  replayList: () => launch('replay-list'),
  joinRoom: room => openRoom(room, 'join'),
  watchRoom: room => openRoom(room, 'watch'),
  scriptState: () => invoke('script_state'),
  updateScripts,
  scriptEnvironments: () => invoke('script_environments'),
  restoreScripts: () => invoke('restore_scripts'),
  clientKind: () => tauriAvailable ? invoke<ClientKind>('client_kind').catch(() => null) : Promise.resolve(null),
  environmentState: () => invoke('environment_state'),
  installEnvironment: async () => {
    await pendingLanguageWrite;
    return invoke('install_environment');
  },
  restoreEnvironment: () => invoke('restore_environment'),
  checkDesktopUpdate: () => invoke('check_desktop_update'),
  pageUpdateStatus: () => invoke('page_update_status'),
  checkPageUpdate: () => invoke('check_page_update'),
  recoverBuiltinPages: () => invoke('recover_builtin_pages'),
  openUpdateDownload: (url = 'https://github.com/301zrg/srvprotianti-desktop/releases/latest/download/srvprotianti-desktop-windows-x64.zip') => {
    if (!/^https:\/\/github\.com\/301zrg\/srvprotianti-desktop\/releases\/(?:latest\/download|download\/v(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*))\/srvprotianti-desktop-windows-x64\.zip$/.test(url)) {
      return Promise.reject(new Error('Invalid application download URL'));
    }
    return invoke('open_external', { url });
  },
  onScriptProgress(callback) { progressCallbacks.add(callback); }
};
window.desktopRegular = () => { void window.SrvproDesktop.regular(); };
window.desktopLadder = () => { void window.SrvproDesktop.ladder(); };
window.desktopUpdateScripts = () => { location.href = '/settings.html?update=1#scripts'; };

async function reportPageReady() {
  // A shell and the local bridge must work before a new package is accepted.
  // Business API requests are deliberately outside this readiness decision.
  if (!tauriAvailable || !document.querySelector('[data-site-shell] nav')) return;
  try {
    await listen<PageUpdate>('srvpro-page-update', event => {
      document.dispatchEvent(new CustomEvent('srvpro-page-update', {detail: event.payload}));
    });
    await invoke('page_ready');
  } catch { /* A missing updater in browser fixtures must not break local actions. */ }
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', () => { void reportPageReady(); }, {once: true});
else void reportPageReady();
