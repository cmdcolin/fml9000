import { createRoot } from "react-dom/client";
import { App } from "./App";
import { connectWebSocket } from "./state";
import "./style.css";

const root = document.getElementById("app");
if (root) {
  connectWebSocket();
  createRoot(root).render(<App />);
}
