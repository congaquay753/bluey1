import Image from "next/image";

import { CharacterGrid } from "@/components/characters/CharacterGrid";
import { Container } from "@/components/ui/Container";
import { SectionTitle } from "@/components/ui/SectionTitle";
import { getCharacters } from "@/lib/api/characters";

export default async function HomePage() {
  const characters = await getCharacters();

  return (
    <>
      <section className="bg-background">
        <Container className="py-6">
          <Image
            src="/images/home/banner.png"
            alt="Welcome to Bluekey"
            width={1075}
            height={457}
            className="h-auto w-full rounded-card"
            priority
          />
        </Container>
      </section>

      <section>
        <Container className="space-y-6 py-10">
          <SectionTitle>Meet the characters</SectionTitle>
          <CharacterGrid characters={characters} />
        </Container>
      </section>
    </>
  );
}
