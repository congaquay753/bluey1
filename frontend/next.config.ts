import type { NextConfig } from "next";

// URL của backend (Axum). Chỉ dùng phía server, không có tiền tố NEXT_PUBLIC_.
// Bỏ "/" ở cuối: "https://x.app/" + "/api/..." thành "//api/..." và Vercel trả 308 lặp vô hạn.
const apiUrl = (process.env.API_URL ?? "http://localhost:8080").replace(/\/+$/, "");

const nextConfig: NextConfig = {
  // Tailwind v4 chạy qua loader của Turbopack (theo docs Next 16: app/getting-started/css.md).
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
      },
    },
  },
  // Ảnh nội dung lưu trên Supabase Storage (bucket công khai "media").
  images: {
    remotePatterns: [
      {
        protocol: "https",
        hostname: "**.supabase.co",
        pathname: "/storage/v1/object/public/media/**",
      },
      // Ảnh đại diện tập phim do backend lấy từ YouTube.
      {
        protocol: "https",
        hostname: "i.ytimg.com",
        pathname: "/vi/**",
      },
    ],
  },
  // Trình duyệt gọi /api/* trên cùng domain FE; Next chuyển tiếp sang backend.
  async rewrites() {
    return [
      {
        source: "/api/:path*",
        destination: `${apiUrl}/api/:path*`,
      },
    ];
  },
};

export default nextConfig;
