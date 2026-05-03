import { useEffect, useMemo, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { listen } from "@tauri-apps/api/event";
import { api } from "./lib/api";
import type { LauncherState, ProgressEvent, ServerStatus, VerifyModsResponse } from "./lib/types";

const DEFAULT_REPO = "ameracraft6-max/7dtd-anime-launcher";
const DEFAULT_CHANNEL = "latest";
const SERVER_IP = "5.39.17.52";
const SERVER_PORT = 26891;
const GITHUB_URL = "https://github.com/ameracraft6-max/7dtd-anime-launcher";

type TabId = "home" | "mods" | "server" | "settings" | "logs";

type NavItem = {
  id: TabId;
  label: string;
  icon: string;
};

const navItems: NavItem[] = [
  { id: "home", label: "Главная", icon: "H" },
  { id: "mods", label: "Моды", icon: "M" },
  { id: "server", label: "Сервер", icon: "S" },
  { id: "settings", label: "Настройки", icon: "N" },
  { id: "logs", label: "Логи", icon: "L" }
];

const stateCopy: Record<LauncherState, { label: string; detail: string }> = {
  idle: { label: "Ожидание", detail: "Готов к проверке" },
  checking: { label: "Проверка", detail: "Смотрим путь и файлы" },
  downloading: { label: "Загрузка", detail: "Скачиваем сборку" },
  syncing: { label: "Синхронизация", detail: "Обновляем Mods" },
  sync_required: { label: "Нужна синхронизация", detail: "Требуется установка" },
  ready: { label: "Готово", detail: "Можно запускать" },
  error: { label: "Ошибка", detail: "Нужна проверка" }
};

function App() {
  const [activeTab, setActiveTab] = useState<TabId>("home");
  const [state, setState] = useState<LauncherState>("idle");
  const [repo, setRepo] = useState(DEFAULT_REPO);
  const [channel, setChannel] = useState(DEFAULT_CHANNEL);
  const [gamePath, setGamePath] = useState("");
  const [log, setLog] = useState<string[]>([]);
  const [archivePath, setArchivePath] = useState("");
  const [useBackup, setUseBackup] = useState(false);
  const [status, setStatus] = useState("Готов к синхронизации");
  const [server, setServer] = useState<ServerStatus | null>(null);
  const [verifyResult, setVerifyResult] = useState<VerifyModsResponse | null>(null);
  const [progress, setProgress] = useState<ProgressEvent | null>(null);

  const canLaunch = useMemo(() => state === "ready" && Boolean(verifyResult?.valid), [state, verifyResult]);
  const isBusy = useMemo(() => ["checking", "downloading", "syncing"].includes(state), [state]);
  const needsSync = Boolean(verifyResult && !verifyResult.valid);
  const serverOnline = Boolean(server?.online);
  const lastChecked = server?.lastChecked ? new Date(server.lastChecked).toLocaleTimeString() : "--:--";
  const activeMods = verifyResult?.valid ? verifyResult.checkedFiles : 0;
  const launchLabel = isBusy ? stateCopy[state].label : canLaunch ? "Играть" : needsSync ? "Установить / обновить" : "Проверить";

  const appendLog = (message: string) => {
    setLog((prev) => [`${new Date().toLocaleTimeString()} - ${message}`, ...prev].slice(0, 80));
  };

  const markConfigDirty = () => {
    setVerifyResult(null);
    if (state === "ready") {
      setState("idle");
      setStatus("Настройки изменены, нужна повторная проверка");
    }
  };

  const refreshServer = async () => {
    try {
      const serverStatus = await api.getServerStatus(SERVER_IP, SERVER_PORT);
      setServer(serverStatus);
    } catch (error) {
      setServer({
        online: false,
        pingMs: null,
        playersOnline: null,
        playersMax: null,
        lastChecked: new Date().toISOString(),
        error: String(error)
      });
    }
  };

  useEffect(() => {
    const init = async () => {
      try {
        const settings = await api.loadSettings();
        if (settings.game_path) setGamePath(settings.game_path);
        setRepo(settings.repo || DEFAULT_REPO);
        setChannel(settings.channel || DEFAULT_CHANNEL);
        if (settings.backup_before_sync) setUseBackup(settings.backup_before_sync);

        const detected = await api.detectGamePath();
        if (!settings.game_path && detected) {
          setGamePath(detected);
          appendLog("Путь игры найден автоматически");
        }

        appendLog(`Профиль сборки: ${settings.repo || DEFAULT_REPO} (${settings.channel || DEFAULT_CHANNEL})`);
      } catch (error) {
        appendLog(`Ошибка инициализации: ${String(error)}`);
      }
    };

    void init();
    void refreshServer();
    let unlistenProgress: (() => void) | null = null;
    void listen<ProgressEvent>("modpack-progress", (event) => {
      setProgress(event.payload);
    }).then((unlisten) => {
      unlistenProgress = unlisten;
    });
    const timer = setInterval(() => {
      void refreshServer();
    }, 15000);

    return () => {
      clearInterval(timer);
      unlistenProgress?.();
    };
  }, []);

  const persist = async () => {
    await api.saveSettings({
      game_path: gamePath,
      repo,
      channel,
      backup_before_sync: useBackup,
      server_ip: SERVER_IP,
      server_port: SERVER_PORT
    });
  };

  const checkPath = async () => {
    setActiveTab("home");
    setState("checking");
    setStatus("Проверяем путь игры и моды...");
    try {
      const result = await api.validateGamePath(gamePath);
      if (!result.valid) throw new Error(result.reason ?? "Невалидный путь");
      appendLog(`Путь валиден: ${result.mods_path}`);

      const mods = await api.verifyMods(gamePath, repo, channel);
      setVerifyResult(mods);
      await persist();

      if (!mods.valid) {
        setState("sync_required");
        setStatus(mods.reason ?? "Моды не установлены или повреждены");
        appendLog(mods.reason ?? "Проверка модов не пройдена");
        return false;
      }

      setState("ready");
      setStatus(`Всё готово: проверено файлов ${mods.checkedFiles}`);
      appendLog(`Моды проверены: ${mods.checkedFiles} файлов, всё совпадает`);
      return true;
    } catch (error) {
      setState("error");
      setVerifyResult(null);
      setStatus("Ошибка проверки");
      appendLog(String(error));
      return false;
    }
  };

  const validateGamePathOnly = async () => {
    const result = await api.validateGamePath(gamePath);
    if (!result.valid) throw new Error(result.reason ?? "Невалидный путь");
    appendLog(`Путь валиден: ${result.mods_path}`);
    await persist();
  };

  const syncMods = async () => {
    setActiveTab("mods");
    setState("downloading");
    setStatus("Скачиваем пакет из GitHub Releases...");
    setProgress({ phase: "download", percent: 0, current: 0, total: 0, message: "Готовим загрузку" });
    try {
      await validateGamePathOnly();

      if (useBackup) {
        appendLog("Создаём резервную копию Mods...");
        await api.createBackup(gamePath);
      }

      const downloaded = await api.downloadModpack(repo, channel);
      setArchivePath(downloaded);
      appendLog(`Архив получен: ${downloaded}`);

      setState("syncing");
      setStatus("Выполняем полную синхронизацию...");
      setProgress({ phase: "extract", percent: 0, current: 0, total: 0, message: "Готовим установку" });
      const output = await api.syncMods(gamePath, downloaded, repo, channel);
      appendLog(output);

      const mods = await api.verifyMods(gamePath, repo, channel);
      setVerifyResult(mods);
      if (!mods.valid) throw new Error(mods.reason ?? "Проверка после синхронизации не пройдена");

      setState("ready");
      setStatus("Синхронизация и проверка завершены. Можно запускать игру");
      setProgress({ phase: "install", percent: 100, current: 1, total: 1, message: "Готово" });
      await persist();
    } catch (error) {
      setState("error");
      setStatus("Ошибка синхронизации");
      appendLog(String(error));
    }
  };

  const openGithub = async () => {
    try {
      await openUrl(GITHUB_URL);
    } catch (error) {
      appendLog(`Не удалось открыть GitHub: ${String(error)}`);
      setStatus("Ошибка открытия ссылки GitHub");
    }
  };

  const launch = async () => {
    try {
      if (!verifyResult?.valid) {
        const checked = await checkPath();
        if (!checked) return;
      }
      const result = await api.launchGame(gamePath);
      appendLog(result);
    } catch (error) {
      setState("error");
      appendLog(String(error));
    }
  };

  const primaryAction = async () => {
    if (canLaunch) {
      await launch();
      return;
    }
    if (needsSync) {
      await syncMods();
      return;
    }
    await checkPath();
  };

  const createBackup = async () => {
    setActiveTab("mods");
    try {
      appendLog("Запускаем ручной backup Mods...");
      const message = await api.createBackup(gamePath);
      appendLog(message);
    } catch (error) {
      setState("error");
      setStatus("Ошибка создания backup");
      appendLog(String(error));
    }
  };

  const statusCards = [
    { label: "Приложение", value: state === "error" ? "Ошибка" : "Работает", tone: state === "error" ? "danger" : "success" },
    { label: "Моды", value: verifyResult?.valid ? "Проверены" : needsSync ? "Нужна установка" : "Нужна проверка", tone: verifyResult?.valid ? "success" : "warning" },
    { label: "Сервер", value: serverOnline ? "Онлайн" : "Оффлайн", tone: serverOnline ? "success" : "danger" },
    { label: "Файлы", value: activeMods ? `${activeMods}` : "--", tone: activeMods ? "accent" : "muted" },
    { label: "Тема", value: "Oled", tone: "info" }
  ];

  return (
    <main className="app-frame">
      <section className="launcher-window" aria-label="7 Days to Die launcher">
        <header className="titlebar">
          <div className="brand">
            <span className="brand-mark">7</span>
            <strong>7DTD Hub</strong>
            <span>by ameracraft</span>
          </div>
          <div className="title-actions" aria-hidden="true">
            <span>list</span>
            <span>gear</span>
            <span>min</span>
            <span>close</span>
          </div>
        </header>

        <div className="app-body">
          <nav className="sidebar" aria-label="Разделы лаунчера">
            {navItems.map((item) => (
              <button
                className={`nav-button ${activeTab === item.id ? "active" : ""}`}
                key={item.id}
                type="button"
                onClick={() => setActiveTab(item.id)}
                aria-label={item.label}
                title={item.label}
              >
                <span>{item.icon}</span>
              </button>
            ))}
          </nav>

          <section className="content-card">
            {activeTab === "home" ? (
              <div className="tab-panel home-panel">
                <div className="section-heading">
                  <div>
                    <p>Быстрый доступ</p>
                    <h1>{status}</h1>
                  </div>
                  <span className={`state-chip ${state}`}>{stateCopy[state].detail}</span>
                </div>

                <div className="power-zone">
                  <button className={`power-button ${canLaunch ? "ready" : ""}`} type="button" onClick={primaryAction} disabled={isBusy}>
                    <span className="power-icon" />
                  </button>
                  <strong>{launchLabel}</strong>
                  <small>{canLaunch ? "Моды готовы, можно запускать" : needsSync ? "Скачаем актуальный релиз и заменим Mods" : "Перед запуском проверим сборку"}</small>
                </div>

                <div className="status-grid">
                  {statusCards.map((card) => (
                    <article className="status-card" key={card.label} data-tone={card.tone}>
                      <span className="card-dot" />
                      <p>{card.label}</p>
                      <strong>{card.value}</strong>
                    </article>
                  ))}
                </div>
              </div>
            ) : null}

            {activeTab === "mods" ? (
              <div className="tab-panel split-panel">
                <div className="panel-column main-column">
                  <div className="section-heading">
                    <div>
                      <p>Управление сборкой</p>
                      <h1>Моды и синхронизация</h1>
                    </div>
                    <span className="state-chip">{channel}</span>
                  </div>

                  <div className="action-row">
                    <button className="primary-action" type="button" onClick={syncMods} disabled={isBusy}>Установить / обновить</button>
                    <button className="soft-action" type="button" onClick={checkPath} disabled={isBusy}>Проверить</button>
                    <button className="soft-action" type="button" onClick={createBackup} disabled={isBusy}>Backup</button>
                  </div>

                  <div className="metrics-row">
                    <div><span>Проверено</span><strong>{verifyResult?.checkedFiles ?? 0}</strong></div>
                    <div><span>Нет файлов</span><strong>{verifyResult?.missingFiles ?? 0}</strong></div>
                    <div><span>Изменено</span><strong>{verifyResult?.changedFiles ?? 0}</strong></div>
                    <div><span>Лишние</span><strong>{verifyResult?.extraFiles ?? 0}</strong></div>
                  </div>

                  <div className="progress-panel" aria-live="polite">
                    <div className="progress-head">
                      <span>{progress?.message ?? "Ожидаем действие"}</span>
                      <strong>{progress ? `${Math.round(progress.percent)}%` : "--"}</strong>
                    </div>
                    <div className="progress-track">
                      <span style={{ width: `${Math.max(0, Math.min(100, progress?.percent ?? 0))}%` }} />
                    </div>
                    <p>{progress?.total ? `${progress.current.toLocaleString()} / ${progress.total.toLocaleString()}` : "Прогресс появится во время скачивания и установки."}</p>
                  </div>

                  <div className="info-box">
                    <span>Последний архив</span>
                    <p>{archivePath || "Архив появится здесь после скачивания релиза."}</p>
                  </div>
                </div>

                <aside className="panel-column side-column">
                  <h2>Безопасность</h2>
                  <label className="switch-row">
                    <input type="checkbox" checked={useBackup} onChange={(event) => setUseBackup(event.target.checked)} />
                    <span>Backup перед синхронизацией</span>
                  </label>
                  <p className="hint">Если включено, лаунчер создаст резервную копию папки Mods перед заменой файлов.</p>
                </aside>
              </div>
            ) : null}

            {activeTab === "server" ? (
              <div className="tab-panel split-panel">
                <div className="panel-column main-column">
                  <div className="section-heading">
                    <div>
                      <p>Мониторинг</p>
                      <h1>{SERVER_IP}:{SERVER_PORT}</h1>
                    </div>
                    <span className={`state-chip ${serverOnline ? "ready" : "error"}`}>{serverOnline ? "Онлайн" : "Оффлайн"}</span>
                  </div>

                  <div className="server-orb-card">
                    <span className={`server-orb ${serverOnline ? "online" : "offline"}`} />
                    <div>
                      <strong>{serverOnline ? "Сервер доступен" : "Нет ответа"}</strong>
                      <p>Последняя проверка: {lastChecked}</p>
                    </div>
                  </div>

                  <div className="metrics-row two-cols">
                    <div><span>Ping</span><strong>{server?.pingMs ?? "N/A"}{server?.pingMs ? " ms" : ""}</strong></div>
                    <div><span>Игроки</span><strong>{server?.playersOnline ?? "N/A"} / {server?.playersMax ?? "N/A"}</strong></div>
                  </div>

                  {server?.error ? <div className="info-box danger"><span>Ошибка</span><p>{server.error}</p></div> : null}
                </div>

                <aside className="panel-column side-column">
                  <h2>Действия</h2>
                  <button className="primary-action full" type="button" onClick={refreshServer}>Обновить статус</button>
                  <button className="soft-action full" type="button" onClick={launch} disabled={isBusy}>Запустить игру</button>
                </aside>
              </div>
            ) : null}

            {activeTab === "settings" ? (
              <div className="tab-panel settings-panel">
                <div className="section-heading">
                  <div>
                    <p>Параметры</p>
                    <h1>Настройки лаунчера</h1>
                  </div>
                  <button className="soft-action" type="button" onClick={openGithub}>GitHub</button>
                </div>

                <div className="form-grid">
                  <label className="field wide">
                    <span>Путь к игре</span>
                    <input
                      value={gamePath}
                      onChange={(event) => { setGamePath(event.target.value); markConfigDirty(); }}
                      placeholder="E:\\SteamLibrary\\steamapps\\common\\7 Days To Die"
                      spellCheck={false}
                    />
                  </label>
                  <label className="field">
                    <span>GitHub repo</span>
                    <input value={repo} onChange={(event) => { setRepo(event.target.value); markConfigDirty(); }} spellCheck={false} />
                  </label>
                  <label className="field">
                    <span>Канал релиза</span>
                    <input value={channel} onChange={(event) => { setChannel(event.target.value); markConfigDirty(); }} spellCheck={false} />
                  </label>
                </div>

                <div className="action-row">
                  <button className="primary-action" type="button" onClick={checkPath} disabled={isBusy}>Сохранить и проверить</button>
                  <button className="soft-action" type="button" onClick={openGithub}>Открыть репозиторий</button>
                </div>
              </div>
            ) : null}

            {activeTab === "logs" ? (
              <div className="tab-panel logs-panel">
                <div className="section-heading">
                  <div>
                    <p>Журнал</p>
                    <h1>События лаунчера</h1>
                  </div>
                  <span className="state-chip">{log.length}/80</span>
                </div>
                <div className="log-list" role="log" aria-live="polite">
                  {log.length === 0 ? <p className="empty-log">Логи появятся здесь...</p> : log.map((line, index) => <p key={`${line}-${index}`}>{line}</p>)}
                </div>
              </div>
            ) : null}
          </section>
        </div>
      </section>
    </main>
  );
}

export default App;
