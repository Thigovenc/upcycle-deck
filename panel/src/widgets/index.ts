import { registerWidget } from "../core/registry";
import { buttonWidget } from "./button";
import { cpuWidget } from "./cpu";
import { pomodoroWidget } from "./pomodoro";

/** Every built-in widget. A new widget is a new folder plus one line here. */
export function registerBuiltInWidgets(): void {
  registerWidget(cpuWidget);
  registerWidget(buttonWidget);
  registerWidget(pomodoroWidget);
}
