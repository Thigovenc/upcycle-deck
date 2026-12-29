import { registerWidget } from "../core/registry";
import { breaksWidget } from "./breaks";
import { buttonWidget } from "./button";
import { calendarWidget } from "./calendar";
import { claudeWidget } from "./claude";
import { cpuWidget } from "./cpu";
import { disksWidget } from "./disks";
import { gpuWidget } from "./gpu";
import { mediaWidget } from "./media";
import { memoryWidget } from "./memory";
import { networkWidget } from "./network";
import { pingWidget } from "./ping";
import { pomodoroWidget } from "./pomodoro";
import { processesWidget } from "./processes";
import { tasksWidget } from "./tasks";
import { waterWidget } from "./water";

/** Every built-in widget. A new widget is a new folder plus one line here. */
export function registerBuiltInWidgets(): void {
  registerWidget(cpuWidget);
  registerWidget(gpuWidget);
  registerWidget(memoryWidget);
  registerWidget(disksWidget);
  registerWidget(networkWidget);
  registerWidget(pingWidget);
  registerWidget(processesWidget);
  registerWidget(mediaWidget);
  registerWidget(tasksWidget);
  registerWidget(calendarWidget);
  registerWidget(buttonWidget);
  registerWidget(pomodoroWidget);
  registerWidget(waterWidget);
  registerWidget(breaksWidget);
  registerWidget(claudeWidget);
}
