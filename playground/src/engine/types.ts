export interface Position {
  line: number;
  column: number;
}
export interface Span {
  start: Position;
  end: Position;
}
export interface Mapping {
  python: Span;
  rust: Span;
  title: string;
  explanation: string;
  event: string;
}
export interface Hint {
  label: string;
  title: string;
  at: Position;
  insert: string;
}
export interface Diagnostic {
  code: string;
  severity: "error";
  hint?: Hint;
  kind: string;
  message: string;
  span: Span;
}
export interface MemoryEvent {
  kind: "shared" | "mutable" | "move";
  owner: string;
  parameter: string;
  function: string;
  result: string;
  before: string[];
  after: string[];
  value: string;
  steps: number[];
}
export interface Translation {
  rust: string;
  diagnostics: Diagnostic[];
  mappings: Mapping[];
  memory: MemoryEvent[];
  prediction: string | null;
}
export type Side = "python" | "rust";
export type Reply = { id: number; data?: Translation; error?: string };
