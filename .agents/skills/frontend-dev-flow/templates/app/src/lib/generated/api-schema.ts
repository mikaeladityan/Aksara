// Stands for the generated types of @aksara/api-client (FD01).
type Json<T> = { content: { "application/json": T } };
type ErrorBody = {
  code: string;
  message: string;
  details?: { path: string; code: string; message: string }[];
};
type Failure = { default: Json<ErrorBody> };

export type Division = {
  id: string;
  name: string;
  status: "active" | "inactive";
  version: number;
  position_count: number;
};
export type CreateDivision = { name: string };

export interface paths {
  "/admin/auth/login": {
    post: {
      requestBody: Json<{ email: string; password: string }>;
      responses: { 200: Json<{ token: string; expires_at: string }> } & Failure;
    };
  };
  "/admin/auth/logout": { post: { responses: { 204: { content: never } } & Failure } };
  "/admin/me": {
    get: {
      responses: {
        200: Json<{ id: string; name: string; email: string; permissions: string[] }>;
      } & Failure;
    };
  };
  "/admin/divisions": {
    get: {
      parameters: { query?: { status?: "active" | "inactive"; sort?: string; cursor?: string } };
      responses: { 200: Json<{ items: Division[]; next_cursor: string | null }> } & Failure;
    };
    post: { requestBody: Json<CreateDivision>; responses: { 201: Json<Division> } & Failure };
  };
  "/admin/divisions/{id}": {
    get: { parameters: { path: { id: string } }; responses: { 200: Json<Division> } & Failure };
    patch: {
      parameters: { path: { id: string } };
      requestBody: Json<{ name: string; version: number }>;
      responses: { 200: Json<Division> } & Failure;
    };
  };
}
