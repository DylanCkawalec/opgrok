/**
 * Every interface this room serves, in the order the kernel registers it.
 *
 * One table, three readers: the room's OpenAPI document, the API screen in the shell, and the test
 * that checks this table against the routes Fastify actually registered. A hand-written route list
 * drifts the moment a route moves; this one cannot, because the test fails on the same commit.
 *
 * Nothing here imports node. The web reads it directly, so the API screen is honest even while the
 * room's API is down.
 */

export type InterfaceMethod = 'GET' | 'POST' | 'DELETE'

export interface RoomInterface {
  method: InterfaceMethod
  /** `:id`, `:slot`, `:probeId`, and `:name` stand for a path parameter. */
  path: string
  /** The OpenAPI operation id, and the name an agent reads. Unique across the room. */
  operationId: string
  /** One sentence for the API screen. Says what the call does here, not what the verb means. */
  what: string
  /** True when the call moves the room, so the caller must send `expectedCcv` or take a 409. */
  moves: boolean
}

/**
 * The table for one slug. `helper` is the room's own lookup name, which is also its operation id —
 * each room names its helper once, in `server/domain.ts`, and never again here.
 */
export function interfaceTable(slug: string, helper = 'helper'): RoomInterface[] {
  const room = `/api/${slug}`
  return [
    { method: 'GET', path: `${room}/rooms`, operationId: 'roomList', what: 'The rooms this profile owns. Ids, names, cut-offs, and ccv.', moves: false },
    { method: 'GET', path: '/health', operationId: 'health', what: `Frozen counts: questions, required, probes, guide cards, and whether the helper has a key.`, moves: false },
    { method: 'GET', path: `${room}/health`, operationId: 'roomHealth', what: 'The same counts under the room prefix.', moves: false },
    { method: 'GET', path: `${room}/guide`, operationId: 'guideList', what: 'Every guide card, one per question.', moves: false },
    { method: 'GET', path: `${room}/guide/:slot`, operationId: 'guideGet', what: 'One guide card. An unknown question returns 404.', moves: false },
    { method: 'GET', path: `${room}/probes/:probeId`, operationId: 'probeGet', what: 'One hidden check. Its origin is owner, public, or either.', moves: false },
    { method: 'POST', path: `${room}/agents/tokens`, operationId: 'agentToken', what: 'Issues a token for this actor. The secret is shown once.', moves: false },
    { method: 'POST', path: `${room}/sessions/connect`, operationId: 'sessionConnect', what: 'Offers a token. A token that is not this actor is refused.', moves: false },
    { method: 'POST', path: `${room}/sessions/approve`, operationId: 'sessionApprove', what: `Rotates the session to the head hash of this room's graph.`, moves: true },
    { method: 'POST', path: `${room}/rooms`, operationId: 'roomCreate', what: `Opens a room. The cut-off date saves the cut-off question.`, moves: false },
    { method: 'GET', path: `${room}/rooms/:id`, operationId: 'roomGet', what: 'The whole view: slots, probes, nodes, the letter, and ccv.', moves: false },
    { method: 'DELETE', path: `${room}/rooms/:id`, operationId: 'roomDelete', what: 'Deletes the room and its graph. It does not come back.', moves: false },
    { method: 'POST', path: `${room}/rooms/:id/intake-block`, operationId: 'intakeBlock', what: 'Reads a block against the room and writes nothing. Refuses a banned token.', moves: true },
    { method: 'POST', path: `${room}/rooms/:id/answer`, operationId: 'answerSave', what: 'Saves, drafts, or records Absence on one question. Draft stays out of the lineup.', moves: true },
    { method: 'POST', path: `${room}/rooms/:id/probes/:probeId/search`, operationId: 'probeSearch', what: 'Marks a public check searched. Coverage stays a proposal. Owner checks are refused.', moves: true },
    { method: 'POST', path: `${room}/rooms/:id/helper`, operationId: helper, what: `Runs ${helper} on one named record. The return is Draft and never paints Saved.`, moves: true },
    { method: 'POST', path: `${room}/rooms/:id/enrich`, operationId: 'questionEnrich', what: 'Drafts one question from text you attach, or from answers already saved. Saves nothing.', moves: true },
    {
      method: 'POST', path: `${room}/rooms/:id/tools/:name`, operationId: 'toolRun',
      what: 'Runs one room tool. The tool list is the room\'s own, and the name is checked before anything is written.', moves: true,
    },
    { method: 'POST', path: `${room}/rooms/:id/acknowledge`, operationId: 'acknowledge', what: 'Acknowledges the open public checks on a question. It does not save the question.', moves: true },
    { method: 'POST', path: `${room}/rooms/:id/compile`, operationId: 'compile', what: `Builds the artifact, or closes with an absence code and no letter.`, moves: true },
    { method: 'GET', path: `${room}/rooms/:id/artifacts/:kind`, operationId: 'artifactGet', what: 'Downloads the letter after a build, or the sealed pack after a commit.', moves: false },
    { method: 'POST', path: `${room}/rooms/:id/commit`, operationId: 'commit', what: 'Seals the pack members onto the private shelf, each with its digest.', moves: true },
    { method: 'POST', path: `${room}/rooms/:id/output/build`, operationId: 'outputBuild', what: 'The same build under the output route. Answers 400 with the absence code.', moves: true },
    { method: 'POST', path: `${room}/rooms/:id/output/commit`, operationId: 'outputCommit', what: 'The same seal under the output route.', moves: true },
    { method: 'POST', path: `${room}/rooms/:id/output/verify`, operationId: 'outputVerify', what: 'Recomputes every member from the stored bytes and re-checks source provenance.', moves: false },
    { method: 'GET', path: `${room}/records`, operationId: 'recordList', what: `This actor's rooms as typed rows: nodes, edges, sources, findings, certificates.`, moves: false },
    { method: 'POST', path: `${room}/import`, operationId: 'packImport', what: 'Verifies a pack you hand it and keeps nothing. A drifted member fails closed.', moves: false },
    { method: 'POST', path: `${room}/verify-fixture`, operationId: 'verifyFixture', what: 'Verifies the pack sitting in a directory on this machine.', moves: false },
    { method: 'POST', path: '/mcp', operationId: 'mcp', what: 'The Model Context Protocol endpoint. JSON-RPC 2.0, one tool per call.', moves: false },
  ]
}

/** What a built room exposes: the routes it actually registered, in registration order. */
export interface RegisteredRoom {
  roomRoutes?: { method: string; url: string }[]
}

/** A built room's real routes, or an empty list when the build predates the collector. */
export function registeredRoutes(app: unknown): { method: string; url: string }[] {
  const rows = (app as RegisteredRoom)?.roomRoutes
  return Array.isArray(rows) ? rows : []
}

/**
 * The declared table against what the app registered. Empty means the OpenAPI document, the API
 * screen, and the running server describe the same room.
 */
export function interfaceDrift(slug: string, helper: string, registered: { method: string; url: string }[]): string[] {
  const declared = interfaceTable(slug, helper).map((row) => `${row.method} ${row.path}`)
  const actual = registered.map((row) => `${row.method} ${row.url}`)
  return [
    ...declared.filter((row) => !actual.includes(row)).map((row) => `declared, never registered: ${row}`),
    ...actual.filter((row) => !declared.includes(row)).map((row) => `registered, never declared: ${row}`),
  ]
}
