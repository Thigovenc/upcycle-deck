import { token } from "./theme";

/**
 * Area chart for 0–100 values on a canvas. Colors and widths come from theme tokens:
 * --accent (set per widget), --chart-stroke, --chart-fill-opacity, --chart-line-width, --chart-grid, --chart-glow.
 */
export function drawAreaChart(canvas: HTMLCanvasElement, values: readonly number[], capacity: number): void {
  const ratio = window.devicePixelRatio || 1;
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  if (width === 0 || height === 0) return;
  if (canvas.width !== Math.round(width * ratio) || canvas.height !== Math.round(height * ratio)) {
    canvas.width = Math.round(width * ratio);
    canvas.height = Math.round(height * ratio);
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
  ctx.clearRect(0, 0, width, height);

  const accent = token(canvas, "--accent", "#2a9d8f");
  const stroke = token(canvas, "--chart-stroke", accent);
  const fillOpacity = Number(token(canvas, "--chart-fill-opacity", "0.35"));
  const lineWidth = Number.parseFloat(token(canvas, "--chart-line-width", "2"));
  const grid = token(canvas, "--chart-grid", "rgba(0,0,0,0.2)");

  ctx.strokeStyle = grid;
  ctx.lineWidth = 1;
  ctx.setLineDash([2, 4]);
  for (const f of [1 / 3, 2 / 3]) {
    ctx.beginPath();
    ctx.moveTo(0, Math.round(height * f) + 0.5);
    ctx.lineTo(width, Math.round(height * f) + 0.5);
    ctx.stroke();
  }
  ctx.setLineDash([]);
  if (values.length < 2) return;

  const step = width / (capacity - 1);
  const start = width - step * (values.length - 1);
  const pad = lineWidth;
  const y = (v: number) => pad + (height - 2 * pad) * (1 - Math.min(100, Math.max(0, v)) / 100);

  ctx.beginPath();
  values.forEach((v, i) => (i === 0 ? ctx.moveTo(start, y(v)) : ctx.lineTo(start + i * step, y(v))));
  ctx.lineJoin = "round";
  ctx.lineWidth = lineWidth;
  ctx.strokeStyle = stroke;
  ctx.shadowColor = stroke;
  ctx.shadowBlur = Number(token(canvas, "--chart-glow", "0")) * ratio;
  ctx.stroke();
  ctx.shadowBlur = 0;

  ctx.lineTo(width, height);
  ctx.lineTo(start, height);
  ctx.closePath();
  ctx.globalAlpha = Number.isFinite(fillOpacity) ? fillOpacity : 0.35;
  ctx.fillStyle = accent;
  ctx.fill();
  ctx.globalAlpha = 1;
}
