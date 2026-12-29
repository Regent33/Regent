'use client';
// Subscriptions beside the API keys. ChatGPT is signed in to; Claude and Google
// don't allow that in other apps, but some of their plans come with credit for
// a key, and this says so. The other plans come with a key of their own.
import { Button } from '@/shared/ui/Button';
import { Loader } from '@/shared/ui/Loader';
import { OpenAiIcon } from '@/shared/ui/iconsSettings';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { FieldRow } from '@/features/settings/presentation/primitives';
import { CLAUDE_CREDIT, GOOGLE_CREDIT, USAGE } from '@/shared/kernel/plan';
import { type PlanState, useChatGptPlan } from '@/shared/state/chatGptPlan';

export function PlansSection() {
  return <PlansPanel vm={useChatGptPlan()} />;
}

export function PlansPanel({ vm }: { vm: PlanState }) {
  const w = t().settings.plans;
  return (
    <div className="mb-6 border-b border-stroke-tertiary pb-4">
      <h3 className="text-[15px] font-[620] text-text-primary">{w.title}</h3>
      {vm.plan !== undefined && <ChatGpt vm={vm} />}
      <Credit name="Claude" hint={w.claude} page={CLAUDE_CREDIT} />
      <Credit name="Google AI" hint={w.google} page={GOOGLE_CREDIT} />
      <FieldRow fit label={w.others} description={w.othersHint} control={null} />
    </div>
  );
}

function ChatGpt({ vm }: { vm: PlanState }) {
  const w = t().settings.plans;
  const plan = vm.plan;
  const signedIn = plan?.signedIn === true && !plan.waiting;
  const hint = plan?.waiting === true ? w.waiting : signedIn ? w.signedIn(plan.who) : w.chatgpt;
  return (
    <FieldRow
      fit
      label="ChatGPT"
      description={
        <>
          <span role="status">{hint}</span>
          {vm.error !== undefined && <span role="alert" className="block text-danger">{vm.error}</span>}
        </>
      }
      control={
        <div className="flex items-center gap-2">
          {signedIn ? (
            <>
              <Button size="sm" variant="secondary" onClick={() => openExternal(USAGE)}>{w.usage}</Button>
              <Button size="sm" variant="ghost" disabled={vm.busy} onClick={vm.signOut}>{vm.busy ? <Loader /> : w.signOut}</Button>
            </>
          ) : plan?.waiting === true ? (
            <Button size="sm" variant="secondary" disabled={vm.busy} onClick={vm.signIn}>{w.again}</Button>
          ) : (
            <>
              {plan?.known === true && <Button size="sm" variant="ghost" disabled={vm.busy} onClick={vm.signInAsAnother}>{w.another}</Button>}
              <Button variant="jet" disabled={vm.busy} onClick={vm.signIn}>
                <OpenAiIcon className="size-4" />
                {w.signIn}
              </Button>
            </>
          )}
        </div>
      }
    />
  );
}

function Credit({ name, hint, page }: { name: string; hint: string; page: string }) {
  const how = t().settings.plans.how;
  return (
    <FieldRow
      fit
      label={name}
      description={hint}
      control={
        <Button size="sm" variant="secondary" aria-label={`${how}: ${name}`} onClick={() => openExternal(page)}>{how}</Button>
      }
    />
  );
}
