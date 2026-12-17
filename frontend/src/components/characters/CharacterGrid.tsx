import type { Character } from "@/lib/api/types";

import { CharacterCard } from "./CharacterCard";

export function CharacterGrid({ characters }: { characters: Character[] }) {
  if (characters.length === 0) {
    return <p className="rounded-card bg-surface p-8 text-center text-muted">No characters yet. Check back soon!</p>;
  }

  return (
    <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
      {characters.map((character) => (
        <li key={character.id}>
          <CharacterCard character={character} />
        </li>
      ))}
    </ul>
  );
}
