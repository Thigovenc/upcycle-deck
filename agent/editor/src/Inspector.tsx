import { CalendarAddress } from "./CalendarAddress";
import { iconNames, iconSvg } from "../../../panel/src/core/icons";
import { getWidget } from "../../../panel/src/core/registry";
import {
  type Action,
  type Config,
  fullUrl,
  HELD_KEYS,
  KEYS,
  newActionId,
  readKeys,
  type WidgetPlacement,
  withoutAction,
  writeKeys,
} from "./config";
import { Tasks } from "./Tasks";

interface Props {
  config: Config;
  widget: WidgetPlacement | undefined;
  onConfig: (next: Config) => void;
  /** `base` is a configuration to change together with the widget. */
  onWidget: (next: WidgetPlacement, base?: Config) => void;
  onRemove: () => void;
}

/** The settings of the selected widget. */
export function Inspector({ config, widget, onConfig, onWidget, onRemove }: Props) {
  if (!widget) {
    return (
      <aside className="inspector">
        <h2>Settings</h2>
        <p>Select a widget on the phone to change it, or add one from the left.</p>
      </aside>
    );
  }

  const action = config.actions.find((a) => a.id === widget.options?.action);
  const setAction = (next: Action) =>
    onConfig({ ...config, actions: config.actions.map((a) => (a.id === next.id ? next : a)) });
  const create = () => {
    const created: Action = { id: newActionId("shortcut", config.actions), label: "New", icon: "app", type: "app", command: "" };
    onWidget({ ...widget, options: { action: created.id } }, { ...config, actions: [...config.actions, created] });
  };

  return (
    <aside className="inspector">
      <h2>{getWidget(widget.widget)?.name ?? widget.widget}</h2>
      {widget.widget === "button" && (
        <>
          <label>
            Shortcut
            <select
              value={action?.id ?? ""}
              onChange={(e) => onWidget({ ...widget, options: e.target.value ? { action: e.target.value } : {} })}
            >
              <option value="">Not set</option>
              {config.actions.map((a) => (
                <option key={a.id} value={a.id}>
                  {a.label || a.id}
                </option>
              ))}
            </select>
          </label>
          <button onClick={create}>New shortcut</button>
          {action && <ActionForm key={action.id} action={action} onChange={setAction} />}
          {action && <button onClick={() => onConfig(withoutAction(config, action.id))}>Delete this shortcut</button>}
        </>
      )}
      {widget.widget === "pomodoro" && (
        <Numbers
          title="Minutes"
          value={config.pomodoro}
          labels={{ focus: "Focus", short_break: "Short break", long_break: "Long break" }}
          note="The long break comes after four focus sessions."
          onChange={(pomodoro) => onConfig({ ...config, pomodoro })}
        />
      )}
      {widget.widget === "water" && (
        <Numbers
          title="Every day"
          value={config.wellness}
          labels={{ water_ml: "Water, in ml" }}
          step={250}
          note="Split into morning, afternoon and evening."
          onChange={(wellness) => onConfig({ ...config, wellness })}
        />
      )}
      {widget.widget === "breaks" && (
        <Numbers
          title="Reminder"
          value={config.wellness}
          labels={{ break_minutes: "Get up every (minutes)" }}
          note="It counts while Upcycle Deck is running, and starts again when you say you got up."
          onChange={(wellness) => onConfig({ ...config, wellness })}
        />
      )}
      {widget.widget === "tasks" && <Tasks />}
      {widget.widget === "calendar" && <CalendarAddress />}
      {widget.widget === "processes" && (
        <fieldset>
          <legend>From the phone</legend>
          <label className="check">
            <input
              type="checkbox"
              checked={config.processes.can_end}
              onChange={(e) => onConfig({ ...config, processes: { can_end: e.target.checked } })}
            />
            Allow ending programs
          </label>
          <p>Any paired phone can then close a program, and what was not saved in it is lost. The phone asks first.</p>
        </fieldset>
      )}
      <button className="danger" onClick={onRemove}>
        Remove widget
      </button>
    </aside>
  );
}

interface NumbersProps<T> {
  title: string;
  value: T;
  /** The settings to show, with their names. */
  labels: Partial<Record<keyof T, string>>;
  step?: number;
  note: string;
  onChange: (next: T) => void;
}

function Numbers<T extends object>({ title, value, labels, step = 1, note, onChange }: NumbersProps<T>) {
  return (
    <fieldset>
      <legend>{title}</legend>
      {(Object.entries(labels) as [keyof T & string, string][]).map(([key, label]) => (
        <label key={key}>
          {label}
          <input
            type="number"
            min={step}
            step={step}
            value={(value[key] as number) || ""}
            onChange={(e) => onChange({ ...value, [key]: Number(e.target.value) })}
          />
        </label>
      ))}
      <p>{note}</p>
    </fieldset>
  );
}

function ActionForm({ action, onChange }: { action: Action; onChange: (next: Action) => void }) {
  const { id, label, icon } = action;
  return (
    <fieldset>
      <legend>What it does</legend>
      <label>
        Name
        <input value={label} onChange={(e) => onChange({ ...action, label: e.target.value })} />
      </label>
      <div className="icons" role="group" aria-label="Icon">
        {iconNames.map((name) => (
          <button
            key={name}
            aria-label={name}
            aria-pressed={(icon ?? "app") === name}
            onClick={() => onChange({ ...action, icon: name })}
            dangerouslySetInnerHTML={{ __html: iconSvg(name) }}
          />
        ))}
      </div>
      <div className="choice" role="group" aria-label="Type">
        <button
          aria-pressed={action.type === "app"}
          onClick={() => action.type !== "app" && onChange({ id, label, icon, type: "app", command: "" })}
        >
          Program
        </button>
        <button
          aria-pressed={action.type === "url"}
          onClick={() => action.type !== "url" && onChange({ id, label, icon, type: "url", url: "" })}
        >
          Website
        </button>
        <button
          aria-pressed={action.type === "keys"}
          onClick={() => action.type !== "keys" && onChange({ id, label, icon, type: "keys", keys: "" })}
        >
          Keys
        </button>
      </div>
      {action.type === "keys" && <KeysFields keys={action.keys} onChange={(keys) => onChange({ ...action, keys })} />}
      {action.type === "url" && (
        <label>
          Address
          <input
            value={action.url}
            placeholder="twitch.tv"
            onChange={(e) => onChange({ ...action, url: e.target.value })}
            onBlur={(e) => onChange({ ...action, url: fullUrl(e.target.value) })}
          />
        </label>
      )}
      {action.type === "app" && (
        <>
          <label>
            Program
            <input
              value={action.command}
              placeholder="calc.exe"
              onChange={(e) => onChange({ ...action, command: e.target.value })}
            />
          </label>
          <label>
            Arguments, one per line (optional)
            <textarea
              rows={3}
              value={(action.args ?? []).join("\n")}
              onChange={(e) => {
                const { args: _, ...rest } = action;
                onChange(e.target.value === "" ? rest : { ...rest, args: e.target.value.split("\n") });
              }}
            />
          </label>
        </>
      )}
    </fieldset>
  );
}

function KeysFields({ keys, onChange }: { keys: string; onChange: (next: string) => void }) {
  const { held, key } = readKeys(keys);
  const toggle = (name: string) => (held.includes(name) ? held.filter((other) => other !== name) : [...held, name]);
  return (
    <>
      <div className="choice" role="group" aria-label="Keys to hold">
        {HELD_KEYS.map((name) => (
          <button key={name} aria-pressed={held.includes(name)} onClick={() => onChange(writeKeys(toggle(name), key))}>
            {name}
          </button>
        ))}
      </div>
      <label>
        Key
        <select value={key} onChange={(e) => onChange(writeKeys(held, e.target.value))}>
          <option value="">Choose a key</option>
          {KEYS.map((name) => (
            <option key={name}>{name}</option>
          ))}
        </select>
      </label>
      <p>Pressed in the window you are using on the PC.</p>
    </>
  );
}
