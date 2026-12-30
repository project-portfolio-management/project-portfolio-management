// Changing an announcement (NC-1 slice 12 part n): what the form sends to `PUT /api/announcements/{pid}`.

import { describe, expect, it } from "vitest";
import {
  ageText,
  announcementEdit,
  excerpt,
  formOf,
  localInput,
  SEVERITY_SYMBOL,
  SEVERITY_TEXT,
  stateLabel,
} from "../../src/lib/announcement-view";
import type { Announcement } from "../../src/lib/api/ppm";

const a: Announcement = {
  pid: "a1",
  title: "Maintenance",
  body: "Down on Sunday",
  severity: "important",
  pinned: false,
  publish_at: "2026-11-27T09:00:30Z",
  expires_at: "2026-11-30T18:00:00Z",
  author_ref: null,
  state: "live",
} as Announcement;

describe("localInput", () => {
  it("writes an instant for a datetime-local input, to the minute, and none as empty", () => {
    const v = localInput(a.publish_at);
    expect(v).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/);
    expect(new Date(v).getTime()).toBe(
      new Date("2026-11-27T09:00:00Z").getTime(),
    );
    expect(localInput(null)).toBe("");
    expect(localInput("soon")).toBe("");
  });
});

describe("announcementEdit", () => {
  it("sends nothing for an unchanged form, seconds on the stored times included", () => {
    expect(announcementEdit(formOf(a), a)).toBeNull();
  });
  it("sends the whole announcement, the expiry always and the publishing time only when it changed", () => {
    const f = { ...formOf(a), title: " Maintenance window ", pinned: true };
    expect(announcementEdit(f, a)).toEqual({
      body: {
        title: "Maintenance window",
        body: "Down on Sunday",
        severity: "important",
        pinned: true,
        expires_at: a.expires_at,
      },
    });
    const later = { ...formOf(a), publish: localInput("2026-11-28T09:00:00Z") };
    expect(announcementEdit(later, a)).toEqual({
      body: {
        title: "Maintenance",
        body: "Down on Sunday",
        severity: "important",
        pinned: false,
        publish_at: "2026-11-28T09:00:00.000Z",
        expires_at: a.expires_at,
      },
    });
  });
  it("clears an expiry left empty, which the service would otherwise do unasked", () => {
    expect(announcementEdit({ ...formOf(a), expires: "" }, a)).toHaveProperty(
      "body.expires_at",
      null,
    );
  });
  it("says every problem first", () => {
    expect(
      announcementEdit({ ...formOf(a), title: " ", body: "x".repeat(4001) }, a),
    ).toEqual({
      problems: ["p.announcements.title_bad", "p.announcements.body_bad"],
    });
    expect(
      announcementEdit(
        { ...formOf(a), expires: localInput("2026-11-26T09:00:00Z") },
        a,
      ),
    ).toEqual({
      problems: ["p.announcements.expires_bad"],
    });
    expect(
      announcementEdit({ ...formOf(a), publish: "not-a-date" }, a),
    ).toEqual({
      problems: ["p.announcements.time_bad"],
    });
    expect(
      announcementEdit({ ...formOf(a), expires: "not-a-date" }, a),
    ).toEqual({
      problems: ["p.announcements.time_bad"],
    });
  });

  it("sends a changed expiry as ISO and treats two absent expiries as unchanged", () => {
    const newExpiry = "2026-12-01T12:30:00.000Z";
    const changed = announcementEdit(
      { ...formOf(a), expires: localInput(newExpiry) },
      a,
    );
    expect(changed).toEqual({
      body: {
        title: "Maintenance",
        body: "Down on Sunday",
        severity: "important",
        pinned: false,
        expires_at: newExpiry,
      },
    });
    const noExpiry: Announcement = { ...a, expires_at: null };
    expect(announcementEdit(formOf(noExpiry), noExpiry)).toBeNull();
  });
});

describe("announcement feed labels, age, excerpt and state", () => {
  it("gives every severity a distinct label and decorative shape", () => {
    expect(SEVERITY_TEXT.info).toBe("Info");
    expect(SEVERITY_TEXT.important).toBe("Important");
    expect(SEVERITY_TEXT.urgent).toBe("Urgent");
    expect(SEVERITY_SYMBOL).toEqual({
      info: "○",
      important: "▲",
      urgent: "■",
    });
  });

  it("formats age across invalid, future, minutes, hours, yesterday and calendar days", () => {
    const now = new Date("2026-11-27T12:00:00Z");
    expect(ageText("not-a-date", now)).toBe("");
    expect(ageText("2026-11-27T12:05:00Z", now)).toBe("scheduled");
    expect(ageText("2026-11-27T11:59:30Z", now)).toBe("just now");
    expect(ageText("2026-11-27T11:45:00Z", now)).toBe("15 min ago");
    expect(ageText("2026-11-27T09:00:00Z", now)).toBe("3 h ago");
    expect(ageText("2026-11-26T10:00:00Z", now)).toBe("yesterday");
    expect(ageText("2026-11-23T10:00:00Z", now)).toBe("4 calendar days ago");
  });

  it("trims excerpts at word boundaries or max length when no late space exists", () => {
    expect(excerpt("  Short   body  ", 30)).toBe("Short body");
    expect(excerpt("Alpha beta gamma delta", 14)).toBe("Alpha beta…");
    expect(excerpt("a " + "x".repeat(20), 10)).toBe("a xxxxxxxx…");
  });

  it("labels scheduled and expired announcements and leaves live empty", () => {
    expect(stateLabel({ state: "live" })).toBe("");
    expect(stateLabel({ state: "scheduled" })).toBe("scheduled");
    expect(stateLabel({ state: "expired" })).toBe("Expired");
  });
});
