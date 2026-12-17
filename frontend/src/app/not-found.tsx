import Link from "next/link";

import { Container } from "@/components/ui/Container";

export default function NotFound() {
  return (
    <Container className="space-y-4 py-20 text-center">
      <h1 className="font-display text-3xl font-bold">Page not found</h1>
      <p className="text-muted">This page wandered off to play.</p>
      <Link href="/" className="font-semibold text-brand-blue hover:underline">
        Back to home
      </Link>
    </Container>
  );
}
