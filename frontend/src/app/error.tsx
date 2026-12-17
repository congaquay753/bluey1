"use client";

import { Button } from "@/components/ui/Button";
import { Container } from "@/components/ui/Container";

export default function Error({ reset }: { error: Error & { digest?: string }; reset: () => void }) {
  return (
    <Container className="space-y-4 py-20 text-center">
      <h1 className="font-display text-3xl font-bold">Oops, something went wrong</h1>
      <p className="text-muted">We couldn&apos;t load this page. Please try again.</p>
      <Button onClick={() => reset()}>Try again</Button>
    </Container>
  );
}
