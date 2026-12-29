import { openUrl } from '@tauri-apps/plugin-opener';
import { err, failure, type Result } from '@/shared/kernel/result';

type Request = (method: string, params: Record<string, unknown>) => Promise<Result<unknown>>;

type Login = { name: string; revision: string; client_id?: string };

export async function signIn(
  params: Login, request: Request, signal?: AbortSignal, open = openUrl, delay = 1000,
): Promise<Result<unknown>> {
  const start = await request('mcp.authorize', params);
  if (!start.ok) return start;
  const rejected = (why: string) => err(failure('rejected', why));
  const challenge = start.value as Record<string, unknown> | null;
  const { name, revision } = params;
  if (challenge?.name !== name || typeof challenge.ticket !== 'string' || !challenge.ticket
    || typeof challenge.url !== 'string') return rejected('Invalid sign-in response.');
  try {
    const url = new URL(challenge.url);
    if (url.protocol !== 'https:' || url.password || url.username || url.hash || !url.searchParams.get('state')) {
      return rejected('Unsafe sign-in address.');
    }
    if (signal?.aborted) return rejected('Sign-in cancelled.');
    await open(url.href);
  } catch {
    return rejected('Could not open the sign-in page.');
  }
  for (let i = 0; i < 160; i++) {
    await new Promise(resolve => setTimeout(resolve, delay));
    if (signal?.aborted) return rejected('Sign-in cancelled.');
    const result = await request('mcp.finish', { name, revision, ticket: challenge.ticket });
    if (!result.ok) return result;
    const reply = result.value as Record<string, unknown> | null;
    if (reply?.name !== name || reply.pending !== true) return result;
  }
  return rejected('Sign-in timed out.');
}
