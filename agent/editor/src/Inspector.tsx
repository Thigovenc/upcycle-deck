import { iconNames, iconSvg } from "../../../panel/src/core/icons";
import { getWidget } from "../../../panel/src/core/registry";
import { type Action, type Config, fullUrl, newActionId, type Pomodoro, type WidgetPlacement, withoutAction } from "./config";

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
        <PomodoroForm value={config.pomodoro} onChange={(pomodoro) => onConfig({ ...config, pomodoro })} />
      )}
      <button className="danger" onClick={onRemove}>
        Remove widget
      </button>
    </aside>
  );
}

function PomodoroForm({ value, onChange }: { value: Pomodoro; onChange: (next: Pomodoro) => void }) {
  const field = (key: keyof Pomodoro, label: string) => (
    <label>
      {label}
      <input
        type="number"
        min={1}
        max={180}
        value={value[key] || ""}
        onChange={(e) => onChange({ ...value, [key]: Number(e.target.value) })}
      />
    </label>
  );
  return (
    <fieldset>
      <legend>Minutes</legend>
      {field("focus", "Focus")}
      {field("short_break", "Short break")}
      {field("long_break", "Long break")}
      <p>The long break comes after four focus sessions.</p>
    </fieldset>
  );
}

function ActionForm({ action, onChange }: { action: Action; onChange: (next: Action) => void }) {
  const { id, label, icon } = action;
  return (
    <fieldset>
      <legend>What it opens</legend>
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
      </div>
      {action.type === "url" ? (
        <label>
          Address
          <input
            value={action.url}
            placeholder="twitch.tv"
            onChange={(e) => onChange({ ...action, url: e.target.value })}
            onBlur={(e) => onChange({ ...action, url: fullUrl(e.target.value) })}
          />
        </label>
      ) : (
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
