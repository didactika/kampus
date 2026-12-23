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
 * Frames a picture before it is sent: the image in a square window, moved by dragging it or with the arrow keys and
 * brought closer with a slider, and the square kept sent as an image of a fixed size.
 */

import Box from "@mui/material/Box";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Slider from "@mui/material/Slider";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useRef, useState } from "react";

import { Button, Icon } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";

/** The side of the window, and of the picture sent, in pixels. */
const WINDOW = 280;
const OUTPUT = 512;

/** How far an arrow key moves the picture, in pixels of the window. */
const STEP = 12;

/** `<PictureCrop file={chosen} onCancel={close} onCrop={(blob) => send(blob)} busy={busy} />` */
export function PictureCrop({ file, busy, onCancel, onCrop }: { readonly file: File | null; readonly busy: boolean; readonly onCancel: () => void; readonly onCrop: (picture: Blob) => void }) {
  const { t } = useI18n();
  const [image, setImage] = useState<HTMLImageElement | null>(null);
  const [broken, setBroken] = useState(false);
  const [zoom, setZoom] = useState(1);
  const [at, setAt] = useState({ x: 0, y: 0 });
  const drag = useRef<{ x: number; y: number; from: { x: number; y: number } } | null>(null);

  useEffect(() => {
    // The picture before is of an address no longer valid.
    setImage(null);
    setBroken(false);
    if (!file) return undefined;
    const url = URL.createObjectURL(file);
    const loaded = new Image();
    loaded.onload = () => {
      setImage(loaded);
      setZoom(1);
      setAt({ x: 0, y: 0 });
    };
    loaded.onerror = () => setBroken(true);
    loaded.src = url;
    return () => {
      loaded.onload = null;
      loaded.onerror = null;
      URL.revokeObjectURL(url);
    };
  }, [file]);

  // The image covers the window at zoom 1, by its shorter side.
  const cover = image ? WINDOW / Math.min(image.naturalWidth, image.naturalHeight) : 1;
  const scale = cover * zoom;
  const width = (image?.naturalWidth ?? 0) * scale;
  const height = (image?.naturalHeight ?? 0) * scale;
  const clamp = (p: { x: number; y: number }) => ({ x: Math.min(0, Math.max(WINDOW - width, p.x)), y: Math.min(0, Math.max(WINDOW - height, p.y)) });
  const placed = clamp(at.x === 0 && at.y === 0 ? { x: (WINDOW - width) / 2, y: (WINDOW - height) / 2 } : at);

  function crop() {
    if (!image) return;
    const canvas = document.createElement("canvas");
    canvas.width = OUTPUT;
    canvas.height = OUTPUT;
    const context = canvas.getContext("2d");
    if (!context) return;
    const ratio = OUTPUT / WINDOW;
    context.drawImage(image, placed.x * ratio, placed.y * ratio, width * ratio, height * ratio);
    canvas.toBlob((blob) => blob && onCrop(blob), "image/png");
  }

  return (
    <Dialog open={file !== null} onClose={() => !busy && onCancel()} maxWidth="xs" fullWidth>
      <DialogTitle>{t("files.picture.frame")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2} sx={{ alignItems: "center", pt: 1 }}>
          <Typography variant="body2" color={broken ? "error" : "text.secondary"} role={broken ? "alert" : undefined}>
            {broken ? t("files.picture.broken") : t("files.picture.frame.lead")}
          </Typography>
          <Box
            role="img"
            aria-label={t("files.picture.window")}
            tabIndex={0}
            onKeyDown={(event) => {
              const step = { ArrowLeft: [STEP, 0], ArrowRight: [-STEP, 0], ArrowUp: [0, STEP], ArrowDown: [0, -STEP] }[event.key];
              if (!step) return;
              event.preventDefault();
              setAt(clamp({ x: placed.x + step[0]!, y: placed.y + step[1]! }));
            }}
            onPointerDown={(event) => {
              (event.target as Element).setPointerCapture?.(event.pointerId);
              drag.current = { x: event.clientX, y: event.clientY, from: placed };
            }}
            onPointerMove={(event) => {
              const start = drag.current;
              if (start) setAt(clamp({ x: start.from.x + event.clientX - start.x, y: start.from.y + event.clientY - start.y }));
            }}
            onPointerUp={() => (drag.current = null)}
            onPointerCancel={() => (drag.current = null)}
            sx={{ position: "relative", inlineSize: WINDOW, blockSize: WINDOW, overflow: "hidden", borderRadius: "50%", cursor: "grab", touchAction: "none", bgcolor: "action.hover", outlineOffset: 3, "&:focus-visible": { outline: 2, outlineColor: "primary.main", outlineStyle: "solid" } }}
          >
            {image ? <Box component="img" src={image.src} alt="" draggable={false} sx={{ position: "absolute", insetInlineStart: 0, insetBlockStart: 0, inlineSize: width, blockSize: height, maxInlineSize: "none", transform: `translate(${placed.x}px, ${placed.y}px)`, userSelect: "none", pointerEvents: "none" }} /> : null}
          </Box>
          <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", inlineSize: WINDOW }}>
            <Icon name="zoom_out" size="small" />
            <Slider value={zoom} min={1} max={3} step={0.05} onChange={(_, value) => setZoom(value as number)} aria-label={t("files.picture.zoom")} />
            <Icon name="zoom_in" size="small" />
          </Stack>
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={onCancel}>
          {t("action.cancel")}
        </Button>
        <Button variant="filled" icon="check" busy={busy} disabled={!image} onClick={crop}>
          {t("files.picture.use")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
