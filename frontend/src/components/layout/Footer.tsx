import { Container } from "@/components/ui/Container";
import { siteConfig } from "@/config/site";

export function Footer() {
  return (
    <footer className="mt-16 border-t border-border bg-surface">
      <Container className="py-8 text-sm text-muted">
        <p>
          © {new Date().getFullYear()} {siteConfig.name}. A fan-made learning project.
        </p>
      </Container>
    </footer>
  );
}
