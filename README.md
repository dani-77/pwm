<h1 align="center">
  <img src="logo.png" alt="pwm logo" width="160"><br>
  PWM

  Pipa Window Manager
</h1>

A minimalistic, yet complete, Penrose X11 Tiling Window Manager that is light and fun to use.

Named in honor of my cat Pipa; an adorable tortoiseshell cat who was with me for almost 15 years and whose name is also the Brazilian word for paper kite;

The P came from diverse places, but the Penrose library couldn't be forgotten. 

The WM you all know from where it came.

## Build Dependencies

- cargo & rust

- libX11-devel, libXft-devel

- make

## Running Dependencies

- alsa-utils (`amixer`, for the bar's volume level widget)

- dbus

- dmenu

- pulseaudio-utils (`pactl`, for the volume keybindings)

- st

- wireless_tools

- [JetBrainsMono Nerd Font](https://www.nerdfonts.com/) (e.g. Void's `nerd-fonts-otf` package)

  The status bar (`src/bar.rs`) renders battery, CPU, RAM, volume and layout
  indicators as icon glyphs from the Nerd Fonts private-use-area ranges (e.g.
  `\u{f2db}` for the CPU chip icon). Every built-in theme (see
  [Configuration](#configuration) below) defaults to the `JetBrainsMono Nerd
  Font` family; without it installed, those icons render as blank space
  instead of a crash, since a missing glyph just draws nothing. If you want a
  different font, set `font` under your theme in `config.toml` to another
  Nerd Font family available on your system.

### Optional dependencies

- setxkbmap and xset (only for the `[keyboard]` section of `config.toml`)

- conky (see [`extras/conky`](extras/conky))

- dunst

- feh

- redshift

- scrot

- slock

- sxhkd

- udiskie

- xautolock

- xcompmgr

# Build / Install

To build and use locally:

```
$ make
```

And then run the package:

```
$ target/release/./pwm
```

To install widely:

```
$ sudo make install
```

Or as a package:

- **Arch Linux**: in the AUR as [`pwm-d77`](https://aur.archlinux.org/packages/pwm-d77)
  (`yay -S pwm-d77`; named `pwm-d77` because the `pwm` AUR name still holds an
  unrelated project's history). The same `PKGBUILD` is in
  [`packaging/arch`](packaging/arch/PKGBUILD).
- **Void Linux**: an `xbps-src` template is in
  [`packaging/void/pwm`](packaging/void/pwm/template) (a copy of the one in
  [`d77void/srcpkgs-d77`](https://github.com/d77void/srcpkgs-d77)).

## Configuration

pwm reads `~/.config/pwm/config.toml` (or `$XDG_CONFIG_HOME/pwm/config.toml`)
once at startup. It's entirely optional - anything you leave out, or the
whole file if you never create one, keeps pwm's built-in defaults, and a
mistake in it falls back safely with a warning rather than stopping pwm from
starting. It isn't watched for changes, but `super + shift + r` - see
[Keybinds](#keybinds) below - gives you a "fake" hot reload: pwm re-execs
itself in place and re-reads `config.toml` from scratch (theme, keybindings,
window/float rules, bar widgets included), all without a full logout/login.
It's not a true in-process reload, so the bar and window borders do flash
briefly while the fresh process starts back up, but your open windows
survive the restart untouched.

The same restart can be triggered from outside with `SIGHUP`
(`pkill -HUP -x pwm`), so scripts and settings tools that edit
`config.toml` can apply their changes without a keypress.

A fully-commented example, listing every available option, is installed to
`/usr/share/pwm/config.toml.example` - copy it to get started:

```
$ mkdir -p ~/.config/pwm
$ cp /usr/share/pwm/config.toml.example ~/.config/pwm/config.toml
```

What you can configure:

- **`[theme]`** - pick one of the built-in themes (`d77`, `gruvbox_dark`,
  `arc_dark`, `dracula`, `tokyo_night`) via `active = "..."`, or define your
  own colors and font under `[theme.<name>]`.
- **`[apps]`** - which programs `terminal`/`launcher`/`locker` spawn, and
  where `startup_script` lives. `startup_script` is run with the active
  theme's name as its first argument (e.g. `startup.sh gruvbox_dark`), so a
  script can pick matching wallpaper art if it wants to - the shipped
  `/etc/xdg/pwm/startup.sh` does exactly that. A script that ignores its
  arguments keeps working unchanged.
- **`[scratchpad]`** - the scratchpad uses the terminal in `[apps]` when it is
  `st`, `xterm`, `uxterm`, `urxvt`, `alacritty` or `kitty`, and `st`
  otherwise. Set `command` here to run something else, and `class` to the
  class of its window, e.g. `command = "xterm -name Notes -e vim"` with
  `class = "Notes"`.
- **`[[window_rule]]`** - which window class opens on which tag. Rules are
  overlaid onto the built-in list by class: one for a class already covered
  replaces just its tag, a new class gets added, and anything you don't
  mention keeps its default rule.
- **`[[float_rule]]`** - which window classes float, centered, instead of
  tiling (handy for popups/dialogs like d77run or pavucontrol), with
  `width_ratio`/`height_ratio` sizing the floating window relative to the
  screen. Unlike `[[window_rule]]`, there's no built-in list - a window
  only floats if you add a rule for its class.
- **`[bar]`** - `widgets`, an ordered list picking which bar widgets show
  (from `workspaces`, `layout`, `window_name`, `cpu`, `ram`, `volume`,
  `wifi`, `battery`, `clock`).
- **`[keyboard]`** - XKB `layout`, `variant`, `model` and `options`
  (applied with `setxkbmap`) and key `repeat_delay`/`repeat_rate` (applied
  with `xset r rate`). Only what you set is touched - without this section
  the keyboard stays as the X server set it up.
- **`[[bind]]`** - remap or add keybindings. Like window rules, entries are
  overlaid onto the built-in keymap key by key - a `[[bind]]` for a key that
  already does something replaces just that one binding, every other
  default stays as-is. See the example file for the full list of actions.

## Keybinds

The keybindings below are the built-in defaults, fully configurable via
`config.toml`'s `[[bind]]` (see [Configuration](#configuration) above):

super + return -> st (suckless terminal)

super + d -> dmenu (suckless menu)

super + t -> lock screen (slock)

super + j/k -> move focus down/up

super + shift + j/k -> swap focused window down/up

super + shift + f -> full screen toggle

super + tab -> toggle back to the previously focused tag

super + 1-9 -> focus tag

super + shift + 1-9 -> move focused window to tag

super + period/comma -> focus next/previous screen

super + m -> next layout

super + shift + m -> previous layout

super + up/down -> increase/decrease windows in the main area

super + left/right -> shrink/expand the main area

super + q -> kill focused window

super + s -> scratchpad toggle

super + x -> session menu (suspend/logout/reboot/shutdown)

super + shift + s -> log current window-manager state (debug)

super + shift + q -> quit WM

super + shift + r -> restart pwm in place (re-reads config.toml, keeps your windows)

XF86AudioRaiseVolume / XF86AudioLowerVolume / XF86AudioMute -> volume up/down/mute (PulseAudio)

Holding `super + shift` also enables mouse control of floating windows: drag
with the left button to move, the right button to resize, or middle-click to
sink a floating window back into the tiled layout.

# Credits

- Huge thanks to [sminez](https://github.com/sminez) for the fantastic Penrose Library, examples and HowTo videos in Youtube.


Happy hacking!

