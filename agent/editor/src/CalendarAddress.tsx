import { invoke } from "@tauri-apps/api/core";
import { type FormEvent, useCallback, useEffect, useState } from "react";

interface Status {
  connected: boolean;
  error: string | null;
}

/** Connects a calendar on the internet. Not part of the configuration, as its address works like a password. */
export function CalendarAddress() {
  const [status, setStatus] = useState<Status>();
  const [address, setAddress] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const refresh = useCallback(async () => setStatus(await invoke<Status>("calendar_status")), []);
  useEffect(() => {
    void refresh();
    const timer = setInterval(() => void refresh(), 2000);
    return () => clearInterval(timer);
  }, [refresh]);

  const change = async (command: string, args?: Record<string, unknown>) => {
    setBusy(true);
    setError("");
    try {
      await invoke(command, args);
      setAddress("");
    } catch (err) {
      setError(String(err));
    }
    setBusy(false);
    await refresh();
  };
  const connect = (event: FormEvent) => {
    event.preventDefault();
    void change("connect_calendar", { address });
  };

  if (!status) return null;
  const problem = error || status.error;
  return (
    <fieldset className="calendar-address">
      <legend>Events</legend>
      {status.connected ? (
        <>
          <p>A calendar is connected.</p>
          <button disabled={busy} onClick={() => void change("disconnect_calendar")}>
            Disconnect
          </button>
        </>
      ) : (
        <form onSubmit={connect}>
          <label>
            Address in the iCal format
            <input
              type="password"
              autoComplete="off"
              placeholder="https://…/basic.ics"
              value={address}
              onChange={(e) => setAddress(e.target.value)}
            />
          </label>
          <button disabled={busy || address.trim() === ""}>{busy ? "Connecting…" : "Connect"}</button>
          <p>
            In Google Calendar: the settings of your calendar, <b>Secret address in iCal format</b>. Whoever has this address can
            read your calendar. It stays on this PC, and phones only get the events.
          </p>
        </form>
      )}
      {problem && <p role="alert">{problem}</p>}
    </fieldset>
  );
}
