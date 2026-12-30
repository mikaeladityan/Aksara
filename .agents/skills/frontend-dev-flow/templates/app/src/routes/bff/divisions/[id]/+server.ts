import { z } from "zod";
import { getDivision } from "#lib/features/divisions/divisions.server.ts";
import type { RequestHandler } from "./$types";

export const GET: RequestHandler = async (event) =>
  Response.json(await getDivision(event, z.uuid().parse(event.params.id)));
