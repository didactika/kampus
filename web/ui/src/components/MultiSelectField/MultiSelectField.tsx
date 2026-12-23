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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------


"use client";

/**
 * A list to choose several from, with its label above it like a text field. The options chosen show in the field as
 * chips, each taken away with its cross or with Backspace; the list opens under it with a search, stays open while
 * options are chosen, marks those chosen and lists the options of a group together under its name. A value with no
 * option is never dropped by choosing others. A hidden input per value carries them in the form around it.
 */

import Autocomplete from "@mui/material/Autocomplete";
import Chip from "@mui/material/Chip";
import FormControl from "@mui/material/FormControl";
import FormHelperText from "@mui/material/FormHelperText";
import FormLabel from "@mui/material/FormLabel";
import ListItemIcon from "@mui/material/ListItemIcon";
import OutlinedInput from "@mui/material/OutlinedInput";
import { useId, useState } from "react";

import { Icon } from "../Icon/index";
import { searchedElsewhere, type SelectOption } from "../SelectField/SelectField";
import { FIELD_WIDTHS, type FieldWidth } from "../TextField/TextField";

/** The props of `MultiSelectField`. */
export interface MultiSelectFieldProps {
  /** The visible label. */
  readonly label: string;
  /** The options. */
  readonly options: readonly SelectOption[];
  /** The values chosen, when the field is controlled. */
  readonly value?: readonly string[];
  /** The values it starts with, when it is not; none otherwise. */
  readonly defaultValue?: readonly string[];
  /** Chooses the values. */
  readonly onChange?: (value: string[]) => void;
  /** The name it submits each value with, in a form. */
  readonly name?: string;
  /** How wide it is, from what its options hold; the whole width when not given. */
  readonly width?: FieldWidth;
  /** Help under the list. */
  readonly hint?: string;
  /** An error to show. */
  readonly error?: string;
  /** Told what is typed, for options that are searched elsewhere: those given are then shown as they are, but the ones
   * chosen, which show only when they match. */
  readonly onSearch?: (words: string) => void;
  /** What the search says while nothing is chosen. */
  readonly placeholder?: string;
  /** What a search that finds nothing says. */
  readonly noMatch?: string;
  readonly id?: string;
  readonly required?: boolean;
  readonly disabled?: boolean;
}

/** `<MultiSelectField label="Groups" name="groups" options={[…]} placeholder="Search" />` */
export function MultiSelectField(props: MultiSelectFieldProps) {
  const { label, options, name, hint, error, id, required, disabled, onChange, placeholder, noMatch, onSearch, width = "full" } = props;
  const own = useId();
  const field = id ?? own;
  const [inner, setInner] = useState<readonly string[]>(props.defaultValue ?? []);
  const value = props.value ?? inner;
  // The chips keep the order the options were chosen in, so the last one chosen is the one Backspace takes away.
  const chosen = value.map((one) => options.find((option) => option.value === one)).filter((option): option is SelectOption => option !== undefined);
  // A value with no option, such as something the reader may not see, is kept as it is: only what shows is taken away.
  const unseen = value.filter((one) => !options.some((option) => option.value === one));
  const choose = (next: string[]) => {
    if (props.value === undefined) setInner(next);
    onChange?.(next);
  };
  const described = [hint ? `${field}-hint` : "", error ? `${field}-error` : ""].filter(Boolean).join(" ") || undefined;

  return (
    <FormControl fullWidth required={required} disabled={disabled} error={Boolean(error)} sx={{ maxInlineSize: FIELD_WIDTHS[width] }}>
      <FormLabel htmlFor={field} id={`${field}-label`}>
        {label}
      </FormLabel>
      <Autocomplete
        multiple
        id={field}
        options={options}
        value={chosen}
        onChange={(_, next) => choose([...unseen, ...next.map((option) => option.value)])}
        getOptionLabel={(option) => option.label}
        getOptionDisabled={(option) => Boolean(option.disabled)}
        isOptionEqualToValue={(option, other) => option.value === other.value}
        groupBy={options.some((o) => o.group !== undefined) ? (option) => option.group ?? "" : undefined}
        disableCloseOnSelect
        {...(onSearch ? searchedElsewhere(value, onSearch) : {})}
        disabled={disabled}
        noOptionsText={noMatch}
        popupIcon={<Icon name="keyboard_arrow_down" />}
        autoHighlight
        renderValue={(items, itemProps) =>
          items.map((option, index) => {
            const { key, ...item } = itemProps({ index });
            return <Chip key={key} {...item} size="small" label={option.label} deleteIcon={<Icon name="close" size="small" />} />;
          })
        }
        renderOption={({ key, ...item }, option, { selected }) => (
          <li key={key} {...item}>
            <ListItemIcon sx={{ minWidth: "28px !important", color: "inherit" }}>{selected ? <Icon name="check" size="small" /> : null}</ListItemIcon>
            {option.label}
          </li>
        )}
        renderInput={(params) => (
          <OutlinedInput
            ref={params.slotProps.input.ref}
            className={params.slotProps.input.className}
            onMouseDown={params.slotProps.input.onMouseDown}
            startAdornment={params.slotProps.input.startAdornment}
            endAdornment={params.slotProps.input.endAdornment}
            fullWidth
            inputProps={{
              ...params.slotProps.htmlInput,
              placeholder: chosen.length ? undefined : placeholder,
              "aria-describedby": described,
              "aria-invalid": error ? true : undefined,
            }}
          />
        )}
      />
      {name ? value.map((one) => <input key={one} type="hidden" name={name} value={one} />) : null}
      {hint ? (
        <FormHelperText id={`${field}-hint`} error={false}>
          {hint}
        </FormHelperText>
      ) : null}
      {error ? <FormHelperText id={`${field}-error`}>{error}</FormHelperText> : null}
    </FormControl>
  );
}
