// Logger léger webview — pas de console.log éparpillé dans le code.
type Level = "debug" | "info" | "warn" | "error";

const PREFIX = "[timbre]";
const isDev: boolean = import.meta.env.DEV;

function emit(level: Level, msg: string, ...rest: unknown[]): void {
  if (level === "debug" && !isDev) return;
  const line = `${PREFIX} ${msg}`;
  if (level === "error") console.error(line, ...rest);
  else if (level === "warn") console.warn(line, ...rest);
  else if (level === "info") console.info(line, ...rest);
  else console.debug(line, ...rest);
}

export const logger = {
  debug: (msg: string, ...rest: unknown[]): void => emit("debug", msg, ...rest),
  info: (msg: string, ...rest: unknown[]): void => emit("info", msg, ...rest),
  warn: (msg: string, ...rest: unknown[]): void => emit("warn", msg, ...rest),
  error: (msg: string, ...rest: unknown[]): void => emit("error", msg, ...rest),
};
