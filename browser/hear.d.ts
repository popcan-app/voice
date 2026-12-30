export type ToWorker =
  | { type: "load"; program: ArrayBuffer; speech: ArrayBuffer; guess?: ArrayBuffer; model: ArrayBuffer }
  | { type: "start"; phrase: number; language?: string; among?: string[]; live?: boolean }
  | { type: "push"; phrase: number; sound: Int16Array }
  | { type: "end"; phrase: number }
  | { type: "cancel"; phrase: number }

export type FromWorker =
  | { type: "loaded"; languages: string[]; memory: number; spent: number }
  | { type: "words"; phrase: number; text: string }
  | { type: "phrase"; phrase: number; text: string; language?: string; spent: number }
  | { type: "failed"; phrase?: number; code: "input" | "language" | "limit" | "model" | "engine"; message: string }
