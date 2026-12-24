export interface Media { width: number; height: number; vertical: boolean; fps: string; duration: number }
export interface Opened { path: string; name: string; media: Media; view: View | null; needs_preview: boolean; preview: string | null }
export interface Word { id: number; text: string; start: number; end: number; confidence: number; language: string }
export interface Caption { id: number; start: number; end: number; speech_end: number; words: Word[]; text: string; lines: string[]; manual: boolean; style: Partial<Style> | null }
export type Mode = "word" | "three" | "sentence";
export interface View { captions: Caption[]; mode: Mode; style: Style; line_chars: number; pause_threshold: number; has_caption_edits: boolean; no_speech: boolean; can_undo: boolean; can_redo: boolean }
export interface Recent { path: string; name: string; exists: boolean }
export interface Style {
  font: string; bold: boolean; size: number; color: string; outline_color: string; outline: number;
  shadow_color: string; shadow_distance: number; shadow_blur: number; box_on: boolean; box_color: string; box_opacity: number;
  uppercase: boolean; x: number; y: number; animation: "none" | "fade" | "pop" | "slide_up";
  highlight_on: boolean; highlight_color: string; highlight_scale: number;
}
export interface Template { name: string; style: Style; mode: Mode; pause_threshold: number; line_chars: number }
export interface Library { all: Template[]; vertical: string | null; horizontal: string | null }
