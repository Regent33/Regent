import { lazy, StrictMode, Suspense } from 'react';
import { createRoot } from 'react-dom/client';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import '@/app/globals.css';
import '@/app/brand.css';
import '@/app/popups.css';
import '@/app/pickers.css';
import '@/app/rail.css';
import '@/app/mac.css';
import '@/app/paper.css';
import '@/app/pages.css';
import '@/app/call.css';
import '@/app/splash.css';
import '@/app/effort.css';
import '@/app/typed.css';
import '@/app/agents.css';
import '@/app/find.css';
import '@/app/diagrams.css';
import { AppShell } from '@/app/presentation/AppShell';
import { followLanguage, loadWords } from '@/shared/i18n/t';
import { keepErrors } from '@/shared/infrastructure/errorLog';
import { Guard } from '@/shared/ui/Guard';
import { hasMacFrame } from '@/shared/infrastructure/window/controls';

// One lazy chunk per route — the per-page code splitting Next.js did
// implicitly. First paint loads only the shell + the visited view; the
// BootSplash overlays the brief Suspense gap, so fallback stays null.
const lazyView = <T extends object>(load: () => Promise<T>, pick: (m: T) => React.ComponentType) =>
  lazy(() => load().then((m) => ({ default: pick(m) })));

const HomeClient = lazyView(
  () => import('@/features/chat/presentation/HomeClient'),
  (m) => m.HomeClient,
);
const ArtifactsView = lazyView(
  () => import('@/features/artifacts/presentation/ArtifactsView'),
  (m) => m.ArtifactsView,
);
const CreateView = lazyView(
  () => import('@/features/regent-create/presentation/CreateView'),
  (m) => m.CreateView,
);
const CronView = lazyView(
  () => import('@/features/cron/presentation/CronView'),
  (m) => m.CronView,
);
const MessagingView = lazyView(
  () => import('@/features/messaging/presentation/MessagingView'),
  (m) => m.MessagingView,
);
const ProfilesView = lazyView(
  () => import('@/features/profiles/presentation/ProfilesView'),
  (m) => m.ProfilesView,
);
const AgentsView = lazyView(
  () => import('@/features/board/presentation/AgentsView'),
  (m) => m.AgentsView,
);
const KanbanView = lazyView(
  () => import('@/features/board/presentation/KanbanView'),
  (m) => m.KanbanView,
);
const GraphView = lazyView(
  () => import('@/features/graph/presentation/GraphView'),
  (m) => m.GraphView,
);

// Dev builds only: the Create page on made-up data, for screenshots. Vite
// replaces import.meta.env.DEV with `false` in a release build, so the import
// and the route are dropped from it entirely.
const CreateFixture = import.meta.env.DEV
  ? lazyView(
      () => import('@/features/regent-create/presentation/dev/CreateFixture'),
      (m) => m.CreateFixture,
    )
  : undefined;
// Likewise the Settings model picker, key rows and Local models panel.
const SettingsFixture = import.meta.env.DEV
  ? lazyView(
      () => import('@/features/settings/presentation/dev/SettingsLocalFixture'),
      (m) => m.SettingsLocalFixture,
    )
  : undefined;

// The overlay window loads this same page at /pointer: Butler Point's arrow
// and Regent anywhere's pill — no shell, no deacon, no routes.
const OverlayPage = lazyView(
  () => import('@/features/pointer/presentation/OverlayPage'),
  (m) => m.OverlayPage,
);

const root = createRoot(document.getElementById('root')!);
keepErrors();
document.documentElement.toggleAttribute('data-mac', hasMacFrame());
// The words come first: English is here already, another language is one small file.
await loadWords();
if (window.location.pathname === '/pointer') {
  followLanguage();
  root.render(
    <Suspense fallback={null}>
      <OverlayPage />
    </Suspense>,
  );
} else root.render(
  <StrictMode>
    <BrowserRouter>
      <Guard><AppShell>
        <Suspense fallback={null}>
          <Routes>
            <Route path="/" element={<HomeClient />} />
            <Route path="/artifacts" element={<ArtifactsView />} />
            {/* One route for /create and /create/<name>, so a project made from the
                empty page keeps its conversation as the address gains a name. */}
            <Route path="/create/:slug?" element={<CreateView />} />
            {CreateFixture !== undefined && <Route path="/dev/create" element={<CreateFixture />} />}
            {SettingsFixture !== undefined && <Route path="/dev/settings" element={<SettingsFixture />} />}
            <Route path="/cron" element={<CronView />} />
            <Route path="/messaging" element={<MessagingView />} />
            <Route path="/profiles" element={<ProfilesView />} />
            <Route path="/agents" element={<AgentsView />} />
            <Route path="/kanban" element={<KanbanView />} />
            <Route path="/graph" element={<GraphView />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        </Suspense>
      </AppShell></Guard>
    </BrowserRouter>
  </StrictMode>,
);
