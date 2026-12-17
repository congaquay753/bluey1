import Image from "next/image";

import { Container } from "@/components/ui/Container";

export default function HomePage() {
  return (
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
  );
}
