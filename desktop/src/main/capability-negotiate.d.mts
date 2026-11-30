export function remoteAllowPair(id: string): [string, string] | null;
export function localNegotiationKnown(): Set<string>;
export function remoteNegotiationKnown(): Set<string>;
export function admitNegotiation(value: unknown, known: Set<string>): string;
export function negotiationResponse(result: string, capability?: string, operation?: string): Response;
export function negotiateLocal(value: unknown): Response;
