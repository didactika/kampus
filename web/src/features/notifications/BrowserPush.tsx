// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   web
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * Push notifications in this browser: whether it receives them, turned on after the person allows it and off again.
 * A browser that cannot receive them, or where the person refused them, says so.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Button, SectionCard, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { useAction } from "../shell/useAction";

/** What this browser does with push notifications. */
type State = "checking" | "unsupported" | "denied" | "off" | "on";

/** A push subscription as the API keeps it. */
interface Kept {
  readonly id: string | null;
  readonly endpoint: string;
}

/** The bytes of a key written in base64url. */
function bytesOf(key: string): Uint8Array<ArrayBuffer> {
  const padded = key.replace(/-/g, "+").replace(/_/g, "/").padEnd(Math.ceil(key.length / 4) * 4, "=");
  const text = window.atob(padded);
  const bytes = new Uint8Array(new ArrayBuffer(text.length));
  for (let index = 0; index < text.length; index += 1) bytes[index] = text.charCodeAt(index);
  return bytes;
}

/** A key of a subscription written in base64url, as the API takes it. */
function textOf(key: ArrayBuffer | null): string {
  if (!key) return "";
  let text = "";
  for (const byte of new Uint8Array(key)) text += String.fromCharCode(byte);
  return window.btoa(text).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

/** `<BrowserPush />` */
export function BrowserPush() {
  const { t } = useI18n();
  const [state, setState] = useState<State>("checking");
  const { busy, run } = useAction();

  useEffect(() => {
    let stale = false;
    async function check(): Promise<State> {
      if (!("serviceWorker" in navigator) || !("PushManager" in window) || !("Notification" in window)) return "unsupported";
      if (Notification.permission === "denied") return "denied";
      const registration = await navigator.serviceWorker.getRegistration("/");
      const subscription = await registration?.pushManager.getSubscription();
      return subscription ? "on" : "off";
    }
    check()
      .then((found) => {
        if (!stale) setState(found);
      })
      .catch(() => {
        if (!stale) setState("unsupported");
      });
    return () => {
      stale = true;
    };
  }, []);

  const turnOn = async () => {
    const permission = await Notification.requestPermission();
    if (permission !== "granted") {
      setState(permission === "denied" ? "denied" : "off");
      return;
    }
    await run(
      async () => {
        const registration = await navigator.serviceWorker.register("/sw.js", { scope: "/" });
        await navigator.serviceWorker.ready;
        const key = await browserApi<{ readonly public_key: string }>("/notify/push-key");
        const subscription = await registration.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: bytesOf(key.public_key) });
        try {
          await browserApi("/notify/push-subscriptions", { method: "POST", body: { endpoint: subscription.endpoint, p256dh: textOf(subscription.getKey("p256dh")), auth: textOf(subscription.getKey("auth")) } });
        } catch (failure) {
          // The browser does not keep a subscription the campus does not know, or it would show as on and receive nothing.
          await subscription.unsubscribe();
          throw failure;
        }
        setState("on");
      },
      { done: t("push.on.done"), otherwise: t("push.failed") },
    );
  };

  const turnOff = () =>
    run(
      async () => {
        const registration = await navigator.serviceWorker.getRegistration("/");
        const subscription = await registration?.pushManager.getSubscription();
        if (subscription) {
          const kept = await browserApi<Kept[]>("/notify/push-subscriptions");
          for (const one of kept) if (one.id && one.endpoint === subscription.endpoint) await browserApi(`/notify/push-subscriptions/${one.id}`, { method: "DELETE" });
          await subscription.unsubscribe();
        }
        setState("off");
      },
      { done: t("push.off.done") },
    );

  if (state === "checking") return null;
  return (
    <SectionCard
      icon="notifications_active"
      title={t("push.title")}
      lead={t("push.lead")}
      actions={
        state === "on" ? (
          <Button variant="outlined" icon="notifications_off" busy={busy} onClick={() => void turnOff()}>
            {t("push.off")}
          </Button>
        ) : state === "off" ? (
          <Button variant="filled" icon="notifications_active" busy={busy} onClick={() => void turnOn()}>
            {t("push.on")}
          </Button>
        ) : undefined
      }
    >
      <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
        <StatusBadge label={t(`push.state.${state}`)} tone={state === "on" ? "success" : state === "off" ? "neutral" : "warning"} />
        <Typography variant="body2" color="text.secondary">
          {t(`push.about.${state}`)}
        </Typography>
      </Stack>
    </SectionCard>
  );
}
