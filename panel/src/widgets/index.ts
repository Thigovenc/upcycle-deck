import { registerWidget } from "../core/registry";
import { breaksWidget } from "./breaks";
import { buttonWidget } from "./button";
import { cpuWidget } from "./cpu";
import { pomodoroWidget } from "./pomodoro";
import { waterWidget } from "./water";

/** Every built-in widget. A new widget is a new folder plus one line here. */
export function registerBuiltInWidgets(): void {
  registerWidget(cpuWidget);
  registerWidget(buttonWidget);
  registerWidget(pomodoroWidget);
  registerWidget(waterWidget);
  registerWidget(breaksWidget);
}
