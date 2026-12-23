import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { ModelsModal } from "./ModelsModal";

it("lists CLI group members without duplicating their shared quota", () => {
  const group = {
    model_name: "Gemini Models", pool_group: "Gemini Models",
    models: ["Gemini Neon", "Gemini Carbon"], window: "weekly",
    percent_remaining: 14.6, reset_at: "",
  };
  const html = renderToStaticMarkup(
    <ModelsModal
      account={{
        id: "test", email: "test@example.com", tier: "PRO", quota: [group],
        quota_refreshed_at: null, created_at: "2026-12-23T00:00:00Z", last_used_at: null,
      }}
      quota_window="weekly" locale="vi" now_ms={0} on_close={() => {}}
    />,
  );
  expect(html).toContain("Gemini Neon");
  expect(html).toContain("Gemini Carbon");
  expect(html.match(/class="models-pool-card /g)).toHaveLength(1);
});
