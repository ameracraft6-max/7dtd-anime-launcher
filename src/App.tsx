import { useEffect, useMemo, useState } from "react";
import { api } from "./lib/api";
import type { LauncherState } from "./lib/types";

const NAV_ITEMS = ["Главная", "Сервера", "Моды", "Новости", "Поддержка"];

function App() {
  const [state, setState] = useState<LauncherState>("idle");
  const [repo, setRepo] = useState("owner/repo");
  const [channel, setChannel] = useState("latest");
  const [gamePath, setGamePath] = useState("");
  const [log, setLog] = useState<string[]>([]);
  const [archivePath, setArchivePath] = useState("");
  const [useBackup, setUseBackup] = useState(false);
  const [status, setStatus] = useState("Готов к настройке");

  const canLaunch = useMemo(() => state === "ready", [state]);

  const appendLog = (message: string) => {
    setLog((prev) => [new Date().toLocaleTimeString() + " • " + message, ...prev].slice(0, 50));
  };

  useEffect(() => {
    const init = async () => {
      try {
        const settings = await api.loadSettings();
        if (settings.game_path) setGamePath(settings.game_path);
        if (settings.channel) setChannel(settings.channel);
        if (settings.backup_before_sync) setUseBackup(settings.backup_before_sync);

        const detected = await api.detectGamePath();
        if (!settings.game_path && detected) {
          setGamePath(detected);
          appendLog("Автообнаружен путь игры");
        }
      } catch (error) {
        appendLog(`Ошибка инициализации: ${String(error)}`);
      }
    };
    void init();
  }, []);

  const persist = async () => {
    await api.saveSettings({ game_path: gamePath, channel, backup_before_sync: useBackup });
  };

  const checkPath = async () => {
    setState("checking");
    setStatus("Проверяем путь игры...");
    try {
      const result = await api.validateGamePath(gamePath);
      if (!result.valid) throw new Error(result.reason ?? "Невалидный путь");
      setState("idle");
      setStatus("Путь подтверждён");
      appendLog(`Путь игры валиден: ${result.mods_path}`);
      await persist();
    } catch (error) {
      setState("error");
      setStatus("Ошибка проверки пути");
      appendLog(String(error));
    }
  };

  const syncMods = async () => {
    setState("downloading");
    setStatus("Скачивание модпака...");
    try {
      await checkPath();
      if (useBackup) {
        appendLog("Создаём резервную копию...");
        await api.createBackup(gamePath);
      }
      const downloaded = await api.downloadModpack(repo, channel);
      setArchivePath(downloaded);
      appendLog(`Архив скачан: ${downloaded}`);

      setState("syncing");
      setStatus("Синхронизация файлов...");
      const output = await api.syncMods(gamePath, downloaded, repo, channel);
      appendLog(output);
      setState("ready");
      setStatus("Модпак готов. Можно запускать игру");
      await persist();
    } catch (error) {
      setState("error");
      setStatus("Ошибка синхронизации");
      appendLog(String(error));
    }
  };

  const launch = async () => {
    try {
      const result = await api.launchGame(gamePath);
      appendLog(result);
    } catch (error) {
      setState("error");
      appendLog(String(error));
    }
  };

  return (
    <main className="launcher-root">
      <div className="backdrop" />
      <section className="launcher-card">
        <header className="topbar">
          <div className="brand">7DTD ANIME</div>
          <nav>
            {NAV_ITEMS.map((item) => (
              <button key={item} className="ghost-btn">{item}</button>
            ))}
          </nav>
          <button className="play-btn" onClick={launch} disabled={!canLaunch}>Начать игру</button>
        </header>

        <div className="content-grid">
          <aside className="left-panel">
            <h3>Выберите источник</h3>
            <label>GitHub repo (`owner/repo`)</label>
            <input value={repo} onChange={(e) => setRepo(e.target.value)} />
            <label>Канал</label>
            <input value={channel} onChange={(e) => setChannel(e.target.value)} />
            <label>Путь к игре</label>
            <input value={gamePath} onChange={(e) => setGamePath(e.target.value)} placeholder="E:\\SteamLibrary\\steamapps\\common\\7 Days To Die" />
            <label className="checkbox">
              <input type="checkbox" checked={useBackup} onChange={(e) => setUseBackup(e.target.checked)} />
              Резервная копия перед обновлением
            </label>
          </aside>

          <section className="right-panel">
            <h3>Синхронизация модов</h3>
            <p className="status">{status}</p>
            <div className="actions">
              <button onClick={checkPath}>Проверить путь</button>
              <button onClick={syncMods}>Скачать и синхронизировать</button>
              <button onClick={() => api.createBackup(gamePath).then((m) => appendLog(m)).catch((e) => appendLog(String(e)))}>
                Создать backup
              </button>
            </div>
            <p className="archive">Текущий архив: {archivePath || "ещё не загружен"}</p>
            <div className="log-box">
              {log.length === 0 ? <p>Логи появятся здесь...</p> : log.map((line) => <p key={line}>{line}</p>)}
            </div>
          </section>
        </div>
      </section>
    </main>
  );
}

export default App;
