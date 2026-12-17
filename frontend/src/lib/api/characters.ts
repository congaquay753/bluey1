import { apiGet } from "./server";
import type { Character } from "./types";

export function getCharacters(): Promise<Character[]> {
  return apiGet<Character[]>("/characters");
}
