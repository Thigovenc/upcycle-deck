import "../../../panel/src/fonts";
import "./style.css";
import { createRoot } from "react-dom/client";
import { registerBuiltInWidgets } from "../../../panel/src/widgets";
import { Editor } from "./Editor";

registerBuiltInWidgets(); // their names and sizes; the preview draws them
createRoot(document.getElementById("root")!).render(<Editor />);
