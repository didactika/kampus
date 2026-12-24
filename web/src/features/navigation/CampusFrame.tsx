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
 * The frame of every page of a campus: a link that skips to the content, the bar of the brand with the main
 * navigation, what waits for the person, the appearance and the account, under it what is seen as another role, and the
 * content. On a narrow window the navigation folds into a drawer.
 */

import AppBar from "@mui/material/AppBar";
import Avatar from "@mui/material/Avatar";
import Box from "@mui/material/Box";
import Button from "@mui/material/Button";
import Container from "@mui/material/Container";
import Divider from "@mui/material/Divider";
import Drawer from "@mui/material/Drawer";
import IconButton from "@mui/material/IconButton";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Badge from "@mui/material/Badge";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Stack from "@mui/material/Stack";
import Toolbar from "@mui/material/Toolbar";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { useId, useState, type ReactNode } from "react";

import { Icon } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import type { Me, MenuItem as MenuEntry, Profile } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { SchemeMenu } from "../../theme/SchemeMenu";
import { CampusFooter } from "./CampusFooter";
import { LanguageMenu } from "./LanguageMenu";
import { labelOf } from "./label";
import { iconOf, placeOf, USUAL_PLACES } from "./places";
import { UnreadProvider, useUnread, type Waiting } from "../notifications/Unread";
import { EditModeProvider, EditModeSwitch } from "../shell/EditMode";
import { NavigationProgress } from "../shell/NavigationProgress";
import type { Viewed } from "../view-as/place";
import { ViewAsBar } from "../view-as/ViewAsBar";
import { helpAddress } from "./help";
import { initialsOf, nameOf } from "../account/names";

/** A place of the main navigation. */
interface Place {
  readonly href: string;
  readonly label: string;
  readonly icon: string;
  readonly children: readonly Place[];
}

/** The widths at which the bar shows the places but has no room for their icons in every language. */
const NO_ROOM_FOR_ICONS = "@media (max-width: 1439px)";

/** What belongs to the person, in the menu of their account. */
const OWN_PLACES = [
  { href: "/account", icon: "person", name: "account.title" },
  { href: "/my-grades", icon: "grading", name: "nav.mygrades" },
  { href: "/calendar", icon: "calendar_month", name: "nav.calendar" },
] as const;

/** The places of a menu of the campus. */
function placesOf(items: readonly MenuEntry[], language: string): Place[] {
  return items.map((item) => ({ href: item.target, label: labelOf(item, language), icon: iconOf(item.target), children: placesOf(item.children, language) }));
}

/** An icon of the bar that leads to what waits for the person, with how much of it they have not read. */
function Door({ href, icon, name, told, count }: { readonly href: string; readonly icon: string; readonly name: string; readonly told: string; readonly count: number }) {
  const here = usePathname() === href;
  return (
    <Tooltip title={name}>
      <IconButton
        color="inherit"
        component={Link}
        href={href}
        aria-current={here ? "page" : undefined}
        aria-label={count ? told : name}
        sx={here ? { bgcolor: "color-mix(in srgb, currentColor 18%, transparent)" } : undefined}
      >
        <Badge badgeContent={count} max={99} color="error" overlap="circular">
          <Icon name={icon} />
        </Badge>
      </IconButton>
    </Tooltip>
  );
}

/** What waits for the person: their messages and their notifications. */
function Doors() {
  const { t } = useI18n();
  const { unread, conversations } = useUnread();
  return (
    <>
      <Door href="/messages" icon="forum" name={t("nav.messages")} told={t("nav.messages.unread", { n: conversations })} count={conversations} />
      <Door href="/notifications" icon="notifications" name={t("nav.notifications")} told={t("nav.notifications.unread", { n: unread })} count={unread} />
    </>
  );
}

/** The props of `CampusFrame`. */
export interface CampusFrameProps {
  /** The signed-in account. */
  readonly account: Me;
  /** The profile of the account, for its name and initials. */
  readonly profile: Profile | null;
  /** The main menu the campus set; the default places when it set none. */
  readonly menu: readonly MenuEntry[];
  /** The footer menu the campus set. */
  readonly footer?: readonly MenuEntry[];
  /** How many notifications and conversations the person has not read; null for whoever has no inbox. */
  readonly waiting: Waiting | null;
  /** Whether the person administers anything of the campus. */
  readonly administers?: boolean;
  /** The address of the handbook, for the help of each screen; no help link without it. */
  readonly help?: string | null;
  /** The logo and the mark of the campus, when it has them. */
  readonly brand?: { readonly name: string | null; readonly logo: string | null; readonly mark: string | null };
  /** What the browser sees as another role, told by a bar over every page. */
  readonly viewed?: Viewed | null;
  /** The page. */
  readonly children: ReactNode;
}

/** The frame of the pages of a campus. */
export function CampusFrame({ account, profile, menu, footer = [], waiting, administers = false, help, viewed = null, children, brand }: CampusFrameProps) {
  const { t, language } = useI18n();
  const places: Place[] = menu.length
    ? placesOf(menu, language)
    : USUAL_PLACES.map(({ href, name }) => ({ href, label: t(name), icon: iconOf(href), children: [] }));
  const shown: Place[] = administers ? [...places, { href: "/admin", label: t("nav.admin"), icon: iconOf("/admin"), children: [] }] : places;
  const [submenu, setSubmenu] = useState<{ anchor: HTMLElement; place: Place } | null>(null);
  const path = usePathname();
  const current = placeOf(
    path,
    shown.flatMap((place) => [place, ...place.children]).map((place) => place.href),
  );
  const router = useRouter();
  const [drawer, setDrawer] = useState(false);
  const [accountMenu, setAccountMenu] = useState<HTMLElement | null>(null);
  const menuId = useId();

  async function signOut() {
    setAccountMenu(null);
    try {
      await browserApi("/identity/auth/sign-out", { method: "POST" });
    } finally {
      router.replace("/sign-in");
      router.refresh();
    }
  }

  /** The help and the appearance: on the bar, or in the drawer where the bar has no room for them. */
  const guide = helpAddress(help, language, path);
  const tools = (
    <>
      {guide ? (
        <Tooltip title={t("nav.help")}>
          <IconButton color="inherit" component="a" href={guide} target="_blank" rel="noopener" aria-label={t("nav.help")}>
            <Icon name="help" />
          </IconButton>
        </Tooltip>
      ) : null}
      <SchemeMenu />
    </>
  );

  return (
    <UnreadProvider initial={waiting}>
      <EditModeProvider>
        {/* The frame speaks to the person whatever language the page inside it is in. */}
        <Box lang={language} sx={{ display: "flex", flexDirection: "column", minBlockSize: "100dvh" }}>
          <Box
            component="a"
            href="#content"
            sx={{
              position: "absolute",
              insetInlineStart: 8,
              top: -48,
              zIndex: "tooltip",
              px: 2,
              py: 1,
              borderRadius: "var(--k-shape-small)",
              bgcolor: "background.paper",
              color: "text.primary",
              "&:focus": { top: 8 },
            }}
          >
            {t("skip")}
          </Box>
          <AppBar
            position="sticky"
            sx={{
              backgroundImage: "var(--k-palette-gradient-bar)",
              color: "brand.contrastText",
            }}
          >
            <Toolbar sx={{ gap: { xs: 0.5, sm: 1 } }}>
              <IconButton color="inherit" aria-label={t("nav.primary")} onClick={() => setDrawer(true)} sx={{ display: { lg: "none" } }}>
                <Icon name="menu" />
              </IconButton>
              <Box component={Link} href="/" aria-label={brand?.name ?? t("app.name")} sx={{ display: "flex", alignItems: "center", gap: 1.5, color: "inherit", textDecoration: "none", minInlineSize: 0, mr: { lg: 2, xl: 3 } }}>
                {brand?.logo ? (
              <Box component="img" src={brand.logo} alt={brand.name ?? t("app.name")} sx={{ blockSize: 36, maxInlineSize: "min(200px, 100%)", minInlineSize: 0, objectFit: "contain" }} />
                ) : (
                  <>
                    <Box component="img" src={brand?.mark ?? "/kampus-icon.svg"} alt="" sx={{ inlineSize: 32, blockSize: 32, objectFit: "contain", borderRadius: "var(--k-shape-small)" }} />
                    <Typography component="span" variant="h4" noWrap sx={{ fontWeight: 600, "@media (max-width: 379px)": { display: "none" } }}>
                  {brand?.name ?? t("app.name")}
                    </Typography>
                  </>
                )}
              </Box>
              <Box component="nav" aria-label={t("nav.primary")} sx={{ display: { xs: "none", lg: "flex" }, gap: 0.5 }}>
                {shown.map((place) => {
                  const here = place.href === current || place.children.some((child) => child.href === current);
                  const look = {
                    color: "inherit",
                    borderRadius: "var(--k-shape-full)",
                    px: 1.75,
                    whiteSpace: "nowrap",
                    // The names of the places come before their icons where the bar has no room for both.
                    [NO_ROOM_FOR_ICONS]: { "& .MuiButton-startIcon": { display: "none" } },
                    bgcolor: here ? "color-mix(in srgb, currentColor 18%, transparent)" : "transparent",
                    "&:hover:not(.Mui-disabled)": { bgcolor: "color-mix(in srgb, currentColor 12%, transparent)" },
                  };
                  return place.children.length ? (
                    <Button
                      key={place.href + place.label}
                      color="inherit"
                      variant="text"
                      aria-haspopup="menu"
                      aria-expanded={submenu?.place.href === place.href ? true : undefined}
                      startIcon={<Icon name={place.icon} size="small" />}
                      endIcon={<Icon name="keyboard_arrow_down" size="small" />}
                      onClick={(event) => setSubmenu({ anchor: event.currentTarget, place })}
                      sx={look}
                    >
                      {place.label}
                    </Button>
                  ) : (
                    <Button
                      key={place.href + place.label}
                      component={Link}
                      href={place.href}
                      color="inherit"
                      variant="text"
                      aria-current={here ? "page" : undefined}
                      startIcon={<Icon name={place.icon} size="small" />}
                      sx={look}
                    >
                      {place.label}
                    </Button>
                  );
                })}
                <Menu lang={language} anchorEl={submenu?.anchor} open={Boolean(submenu)} onClose={() => setSubmenu(null)}>
                  {submenu?.place.children.map((child) => (
                    <MenuItem key={child.href + child.label} component={Link} href={child.href} onClick={() => setSubmenu(null)} selected={child.href === current}>
                      <ListItemIcon>
                        <Icon name={child.icon} size="small" />
                      </ListItemIcon>
                      {child.label}
                    </MenuItem>
                  ))}
                </Menu>
              </Box>
              <Box sx={{ flex: 1 }} />
              <EditModeSwitch />
              <Doors />
              <Box sx={{ display: { xs: "none", sm: "flex" }, alignItems: "center", gap: 1 }}>
                {tools}
              </Box>
              <IconButton
                color="inherit"
                aria-label={t("nav.account")}
                aria-haspopup="menu"
                aria-controls={accountMenu ? menuId : undefined}
                aria-expanded={accountMenu ? true : undefined}
                onClick={(event) => setAccountMenu(event.currentTarget)}
              >
                <Avatar sx={{ inlineSize: 34, blockSize: 34, fontSize: "0.8125rem", fontWeight: 700, bgcolor: "color-mix(in srgb, currentColor 20%, transparent)", color: "inherit", border: "1px solid color-mix(in srgb, currentColor 35%, transparent)" }}>
                  {initialsOf(profile, account)}
                </Avatar>
              </IconButton>
              <Menu
                id={menuId}
                lang={language}
                anchorEl={accountMenu}
                open={Boolean(accountMenu)}
                onClose={() => setAccountMenu(null)}
                anchorOrigin={{ vertical: "bottom", horizontal: "right" }}
                transformOrigin={{ vertical: "top", horizontal: "right" }}
                slotProps={{ paper: { sx: { minInlineSize: 260, mt: 1 } } }}
              >
                <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", px: 1.5, py: 1.25 }}>
                  <Avatar sx={{ inlineSize: 40, blockSize: 40, fontSize: "0.875rem", fontWeight: 700, backgroundImage: "var(--k-palette-gradient-primary)", color: "primary.contrastText" }}>
                    {initialsOf(profile, account)}
                  </Avatar>
                  <Box sx={{ minInlineSize: 0 }}>
                    <Typography variant="subtitle2" noWrap>
                      {nameOf(profile, account)}
                    </Typography>
                    <Typography variant="caption" color="text.secondary" noWrap component="p">
                      {account.email}
                    </Typography>
                  </Box>
                </Stack>
                <Divider sx={{ my: 0.5 }} />
                {OWN_PLACES.map(({ href, icon, name }) => (
                  <MenuItem key={href} component={Link} href={href} selected={path === href} onClick={() => setAccountMenu(null)}>
                    <ListItemIcon>
                      <Icon name={icon} size="small" />
                    </ListItemIcon>
                    {t(name)}
                  </MenuItem>
                ))}
                <Divider sx={{ my: 0.5 }} />
                <MenuItem component={Link} href="/notifications/preferences" selected={path === "/notifications/preferences"} onClick={() => setAccountMenu(null)}>
                  <ListItemIcon>
                    <Icon name="tune" size="small" />
                  </ListItemIcon>
                  {t("nav.preferences")}
                </MenuItem>
                <LanguageMenu profile={profile} onDone={() => setAccountMenu(null)} />
                <Divider sx={{ my: 0.5 }} />
                <MenuItem onClick={() => void signOut()}>
                  <ListItemIcon>
                    <Icon name="logout" size="small" />
                  </ListItemIcon>
                  {t("nav.signout")}
                </MenuItem>
              </Menu>
            </Toolbar>
            <ViewAsBar viewed={viewed} />
            <NavigationProgress />
          </AppBar>
          <Drawer lang={language} open={drawer} onClose={() => setDrawer(false)}>
            <Box component="nav" aria-label={t("nav.primary")} sx={{ inlineSize: 280, pt: 2 }}>
              <List>
                {shown.flatMap((place) => [place, ...place.children]).map((place) => (
                  <ListItem key={place.href + place.label} disablePadding>
                    <ListItemButton
                      component={Link}
                      href={place.href}
                      selected={place.href === current}
                      aria-current={place.href === current ? "page" : undefined}
                      onClick={() => setDrawer(false)}
                      sx={{ mx: 1, borderRadius: "var(--k-shape-full)" }}
                    >
                      <ListItemIcon>
                        <Icon name={place.icon} />
                      </ListItemIcon>
                      <ListItemText primary={place.label} />
                    </ListItemButton>
                  </ListItem>
                ))}
              </List>
              <Divider sx={{ mx: 2, my: 1, display: { sm: "none" } }} />
              <Stack direction="row" spacing={1} sx={{ display: { xs: "flex", sm: "none" }, alignItems: "center", px: 2, py: 1 }}>
                {tools}
              </Stack>
            </Box>
          </Drawer>
          <Container component="main" id="content" tabIndex={-1} maxWidth="lg" sx={{ py: { xs: 3, md: 5 }, outline: "none", flex: 1 }}>
            {children}
          </Container>
          <CampusFooter items={footer} administers={administers} help={guide} name={brand?.name ?? t("app.name")} mark={brand?.mark ?? undefined} />
        </Box>
      </EditModeProvider>
    </UnreadProvider>
  );
}
