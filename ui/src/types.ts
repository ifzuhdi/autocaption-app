export interface Media { width: number; height: number; vertical: boolean; fps: string; duration: number }
export interface Opened { path: string; name: string; media: Media }
export interface Word { id: number; text: string; start: number; end: number; confidence: number; language: string }
export interface Caption { id: number; start: number; end: number; speech_end: number; words: Word[]; text: string; lines: string[]; manual: boolean; overridden?: boolean }
export type Mode = "word" | "three" | "sentence";
export interface View { captions: Caption[]; mode: Mode }
