// Cấu hình chung của trang. Thêm trang vào menu = thêm 1 dòng trong `nav`.
export const siteConfig = {
  name: "Bluekey",
  description: "Meet the characters, watch episodes and find fun activities.",
  logo: { src: "/images/brand/logo.png", width: 651, height: 426 },
  nav: [
    { label: "Home", href: "/" },
    { label: "Episodes", href: "/episodes" },
  ],
} as const;

export type NavItem = (typeof siteConfig.nav)[number];
