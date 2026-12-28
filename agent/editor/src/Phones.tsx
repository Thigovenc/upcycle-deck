import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";

/** Mirrors `QrInvitation` in the desktop's `commands.rs`. */
interface Invitation {
  qr: string[];
  address: string;
  code: string;
  fingerprint: string;
  seconds: number;
  lan: boolean;
}

export interface Device {
  id: string;
  name: string;
}

/** Pairs new phones and removes old ones. */
export function Phones({ onClose }: { onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [devices, setDevices] = useState<Device[]>([]);
  const [invitation, setInvitation] = useState<Invitation | null>(null);
  const [left, setLeft] = useState(0);
  const [message, setMessage] = useState("");
  const known = useRef<Set<string> | null>(null);

  const invite = useCallback(async () => {
    setMessage("");
    try {
      const next = await invoke<Invitation>("invite");
      setInvitation(next);
      setLeft(next.seconds);
    } catch (err) {
      setMessage(String(err));
    }
  }, []);

  useEffect(() => {
    dialog.current?.showModal();
    let first = true;
    // The phone pairs with the agent, not with this window, so look for it on the list.
    const refresh = async () => {
      const list = await invoke<Device[]>("devices");
      const added = known.current && list.find((d) => !known.current!.has(d.id));
      known.current = new Set(list.map((d) => d.id));
      setDevices(list);
      if (added) {
        setInvitation(null);
        setMessage(`${added.name} is paired.`);
      }
      if (first && list.length === 0) void invite();
      first = false;
    };
    void refresh();
    const timer = setInterval(() => {
      void refresh();
      setLeft((seconds) => Math.max(0, seconds - 1));
    }, 1000);
    return () => {
      clearInterval(timer);
      void invoke("cancel_invitation");
    };
  }, [invite]);

  const forget = async (device: Device) => {
    if (!window.confirm(`Remove ${device.name}? It loses access right away.`)) return;
    try {
      await invoke("forget_device", { id: device.id });
      setDevices((list) => list.filter((d) => d.id !== device.id));
      setMessage(`${device.name} was removed.`);
    } catch (err) {
      setMessage(String(err));
    }
  };

  return (
    <dialog ref={dialog} className="phones" aria-labelledby="phones-title" onClose={onClose}>
      <header>
        <h2 id="phones-title">Phones</h2>
        <button onClick={() => dialog.current?.close()}>Close</button>
      </header>
      <p className="phones__message" role="status">
        {message}
      </p>

      {invitation && left > 0 ? (
        <div className="invitation">
          <Qr rows={invitation.qr} />
          <div>
            <p>
              In the Upcycle Deck app, tap <strong>Scan the QR code</strong>. It works once, for{" "}
              {Math.floor(left / 60)}:{String(left % 60).padStart(2, "0")}.
            </p>
            {!invitation.lan && (
              <p className="invitation__usb">
                This only works with the phone on a USB cable. For Wi-Fi, start the agent with <code>--lan</code>.
              </p>
            )}
            <details>
              <summary>No camera? Type it</summary>
              <dl>
                <dt>Address</dt>
                <dd>{invitation.address}</dd>
                <dt>Code</dt>
                <dd>{invitation.code}</dd>
                <dt>The phone must show exactly this</dt>
                <dd className="fingerprint">{invitation.fingerprint}</dd>
              </dl>
            </details>
          </div>
        </div>
      ) : (
        <div>
          {invitation && <p>The code expired.</p>}
          <button className="primary" onClick={() => void invite()}>
            {invitation ? "Show a new code" : "Pair a phone"}
          </button>
        </div>
      )}

      {devices.length > 0 && (
        <>
          <h3>Paired</h3>
          <ul>
            {devices.map((device) => (
              <li key={device.id}>
                <span>{device.name}</span>
                <button aria-label={`Remove ${device.name}`} onClick={() => void forget(device)}>
                  Remove
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </dialog>
  );
}

function Qr({ rows }: { rows: string[] }) {
  // Scanners need a light margin of four squares around the code.
  const size = rows.length + 8;
  const path = rows
    .flatMap((row, y) => [...row].map((square, x) => (square === "#" ? `M${x + 4} ${y + 4}h1v1h-1z` : "")))
    .join("");
  return (
    <svg className="qr" viewBox={`0 0 ${size} ${size}`} role="img" aria-label="QR code to pair a phone" shapeRendering="crispEdges">
      <rect width={size} height={size} fill="#fff" />
      <path d={path} fill="#000" />
    </svg>
  );
}
