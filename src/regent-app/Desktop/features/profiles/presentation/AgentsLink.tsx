'use client';
// Profiles are who you talk to. This line leads to the ones who do tasks.
import { t } from '@/shared/i18n/t';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { Button } from '@/shared/ui/Button';

export function AgentsLink() {
  const s = t().profiles;
  const router = useRouter();
  return (
    <p className="on-paper mt-1 flex w-fit max-w-full flex-wrap items-center text-[13px] text-text-secondary">
      {s.agentsHint}
      <Button size="sm" variant="textStrong" onClick={() => router.push('/agents')}>
        {s.agentsOpen}
      </Button>
    </p>
  );
}
