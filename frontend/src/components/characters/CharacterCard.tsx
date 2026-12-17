import { Card } from "@/components/ui/Card";
import { SmartImage } from "@/components/ui/SmartImage";
import type { Character } from "@/lib/api/types";

export function CharacterCard({ character }: { character: Character }) {
  return (
    <Card>
      <div className="relative aspect-square bg-brand-cream">
        <SmartImage
          src={character.image_url}
          alt={character.name}
          fill
          sizes="(min-width: 1024px) 25vw, (min-width: 640px) 33vw, 50vw"
          className="object-contain p-4"
        />
      </div>
      <div className="p-4">
        <h3 className="font-display text-xl font-bold">{character.name}</h3>
        {character.role && <p className="text-sm text-muted">{character.role}</p>}
      </div>
    </Card>
  );
}
