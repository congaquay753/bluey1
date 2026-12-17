// Kiểu dữ liệu khớp với phản hồi của backend.

/** Vỏ thành công: { "data": ... } */
export type ApiData<T> = { data: T };

/** Vỏ lỗi: { "error": { "code", "message" } } */
export type ApiErrorBody = {
  error: { code: string; message: string };
};

export type Character = {
  id: string;
  slug: string;
  name: string;
  role: string | null;
  bio: string | null;
  image_url: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
};
