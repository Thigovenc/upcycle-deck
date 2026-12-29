import { invoke } from "@tauri-apps/api/core";
import { type FormEvent, useCallback, useEffect, useState } from "react";
import type { Task } from "../../../panel/src/core/types";

/** Writes the to-do list. It is not part of the configuration, so every change is saved right away. */
export function Tasks() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [text, setText] = useState("");
  const [error, setError] = useState("");

  const refresh = useCallback(async () => setTasks(await invoke<Task[]>("tasks")), []);
  useEffect(() => {
    void refresh();
    // Phones mark tasks too.
    const timer = setInterval(() => void refresh(), 2000);
    return () => clearInterval(timer);
  }, [refresh]);

  const change = async (command: string, args?: Record<string, unknown>) => {
    try {
      await invoke(command, args);
      setError("");
      return true;
    } catch (err) {
      setError(String(err));
      return false;
    } finally {
      await refresh();
    }
  };
  const add = async (event: FormEvent) => {
    event.preventDefault();
    if (await change("add_task", { text })) setText("");
  };

  return (
    <fieldset className="tasks-list">
      <legend>To do</legend>
      <form onSubmit={(event) => void add(event)}>
        <input aria-label="New task" placeholder="New task" value={text} maxLength={200} onChange={(e) => setText(e.target.value)} />
        <button disabled={text.trim() === ""}>Add</button>
      </form>
      {error && <p role="alert">{error}</p>}
      <ul>
        {tasks.map(({ id, text, done }) => (
          <li key={id}>
            <label className="check">
              <input type="checkbox" checked={done} onChange={() => void change("mark_task", { id, done: !done })} />
              <span>{text}</span>
            </label>
            <button aria-label={`Remove ${text}`} onClick={() => void change("remove_task", { id })}>
              ×
            </button>
          </li>
        ))}
      </ul>
      {tasks.some((task) => task.done) && <button onClick={() => void change("remove_done_tasks")}>Remove the done ones</button>}
      <p>Saved as you go. The phone can only mark them.</p>
    </fieldset>
  );
}
