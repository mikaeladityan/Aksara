/** Liveness for the proxy. It calls nothing: the API has its own check. */
export const GET = () => new Response("ok");
