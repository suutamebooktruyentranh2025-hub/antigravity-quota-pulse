import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { ActiveHeroSection } from "./ActiveHeroSection";

function renderSnapshot(busy: boolean, locale: "vi" | "en") {
  const noop = () => {};
  const html = renderToStaticMarkup(
    <ActiveHeroSection
      current_account={{
        id: "saved", email: "saved@example.com", tier: null, quota: [],
        quota_refreshed_at: null, created_at: "2026-12-23T00:00:00Z", last_used_at: null,
      }}
      accounts_count={3}
      quota_window="weekly"
      now_ms={0}
      locale={locale}
      busy={busy}
      controls_locked={busy}
      hero_copied={false}
      on_refresh={noop}
      on_copy_email={noop}
      on_open_models={noop}
      on_edit_meta={noop}
    />,
  );
  return html;
}

it("keeps one shared refresh button outside the latest snapshot", () => {
  for (const locale of ["vi", "en"] as const) {
    const html = renderSnapshot(false, locale);
    expect(html.match(/<button[^>]*>[\s\S]*?<\/button>/g)?.filter(button =>
      button.includes("Làm mới") || button.includes("Refresh"))).toHaveLength(1);
    expect(html.split("</article>")[1]).toContain(locale === "vi" ? "Làm mới từ CLI" : "Refresh from CLI");
  }
});

it("locks the shared refresh button during a request", () => {
  expect(renderSnapshot(true, "vi")).toMatch(/<button[^>]*disabled=""[^>]*aria-busy="true"/);
});
