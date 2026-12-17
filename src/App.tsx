import { APP_TITLE, UI_MESSAGES } from '@/constants/ui';

export default function App() {
  return (
    <main className="app-shell">
      <header className="app-header">
        <h1>{APP_TITLE}</h1>
      </header>
      <section className="app-content">
        <p>{UI_MESSAGES.scaffoldReady}</p>
      </section>
    </main>
  );
}
