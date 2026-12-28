/** Short message at the bottom of the screen. */
export function toast(message: string, kind: "info" | "error" = "info"): void {
  const host = document.getElementById("toasts");
  if (!host) return;
  const el = document.createElement("div");
  el.className = `toast toast--${kind}`;
  el.setAttribute("role", "status");
  el.textContent = message;
  host.append(el);
  setTimeout(() => el.classList.add("toast--leaving"), 2200);
  setTimeout(() => el.remove(), 2600);
}
