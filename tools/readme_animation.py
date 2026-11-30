#!/usr/bin/env python3
# Render the README animation. Requires Python 3 and Pillow.
# Run: python tools/readme_animation.py
# Optional: --output /tmp/plugin-chain.gif --font-dir /path/to/dejavu

from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


class PluginAnimation:
    """Draw loading, binding and calls on a fixed, readable timeline."""

    WIDTH, HEIGHT, SCALE = 1200, 580, 2
    FPS, SECONDS = 20, 22
    BACKGROUND = '#0e1422'
    PANEL = '#182234'
    BORDER = '#344158'
    TEXT = '#edf3ff'
    MUTED = '#9aacc5'
    BLUE = '#64c7ff'
    PURPLE = '#bc9aff'
    GREEN = '#70e1b5'

    def __init__(self, font_dir):
        self.fonts = {
            name: ImageFont.truetype(str(font_dir / file), size * self.SCALE)
            for name, file, size in (
                ('title', 'DejaVuSans-Bold.ttf', 30),
                ('heading', 'DejaVuSans-Bold.ttf', 25),
                ('body', 'DejaVuSans.ttf', 19),
                ('small', 'DejaVuSans.ttf', 16),
                ('code', 'DejaVuSansMono.ttf', 19),
            )
        }

    @staticmethod
    def progress(time, start, duration):
        return max(0, min(1, (time - start) / duration))

    def box(self, bounds, fill, outline=None, radius=12, width=1):
        self.draw.rounded_rectangle(
            tuple(round(v * self.SCALE) for v in bounds),
            radius=radius * self.SCALE, fill=fill, outline=outline,
            width=width * self.SCALE,
        )

    def text(self, xy, text, font='body', fill=None):
        self.draw.text(tuple(round(v * self.SCALE) for v in xy), text,
                       font=self.fonts[font], fill=fill or self.TEXT)

    def line(self, points, color, width=2):
        self.draw.line([(round(x * self.SCALE), round(y * self.SCALE))
                        for x, y in points], fill=color,
                       width=width * self.SCALE, joint='curve')

    def dot(self, x, y, color, radius=6):
        self.draw.ellipse(tuple(round(v * self.SCALE) for v in
                               (x-radius, y-radius, x+radius, y+radius)), fill=color)

    def card(self, x, name, role, accent, status):
        self.box((x, 190, x+280, 458), self.PANEL, self.BORDER, 20)
        self.box((x+20, 212, x+25, 240), accent, radius=2)
        self.text((x+38, 210), name, 'heading')
        self.text((x+20, 253), role, 'small', self.MUTED)
        self.text((x+20, 428), status, 'small', accent)

    def interface(self, x, y, title, code, color, active=False):
        self.box((x+18, y, x+262, y+64), '#101a2b', color if active else self.BORDER)
        self.text((x+30, y+8), title, 'small', color)
        self.text((x+30, y+32), code, 'code')

    def connection(self, points, color, amount, label):
        # Reveal the binding from caller to implementation before sending calls.
        lengths = [abs(b[0]-a[0])+abs(b[1]-a[1]) for a, b in zip(points, points[1:])]
        remaining = sum(lengths) * amount
        for a, b, length in zip(points, points[1:], lengths):
            fraction = min(1, remaining / length)
            if fraction <= 0:
                break
            end = (a[0]+(b[0]-a[0])*fraction, a[1]+(b[1]-a[1])*fraction)
            self.line([a, end], color, 3)
            remaining -= length
        if amount == 1:
            x, y = points[-1]
            self.line([(x-8, y-6), (x, y), (x-8, y+6)], color, 3)
            self.text((points[0][0]+17, points[0][1]-28), label, 'small', color)

    def pulse(self, points, amount, color):
        lengths = [abs(b[0]-a[0])+abs(b[1]-a[1]) for a, b in zip(points, points[1:])]
        remaining = sum(lengths) * amount
        for a, b, length in zip(points, points[1:], lengths):
            if remaining <= length:
                fraction = remaining / length
                x, y = a[0]+(b[0]-a[0])*fraction, a[1]+(b[1]-a[1])*fraction
                self.dot(x, y, self.PANEL, 12)
                self.dot(x, y, color, 8)
                self.dot(x, y, '#ffffff', 3)
                return
            remaining -= length

    def topology_frame(self, time):
        """Expand the original chain into a system of independently shipped plugins."""
        if not hasattr(self, 'chain_image'):
            self.chain_image = self.frame(10.95)
        self.image = Image.new('RGB', (self.WIDTH*self.SCALE, self.HEIGHT*self.SCALE), self.BACKGROUND)
        self.draw = ImageDraw.Draw(self.image)
        self.text((48, 30), 'TraitPort', 'title')
        self.text((212, 40), 'Rust traits. Native plugins.', 'body', self.MUTED)
        self.box((984, 32, 1152, 68), self.PANEL)
        self.text((1002, 40), '03 / EVOLVE', 'small', self.GREEN)
        self.text((48, 100), 'One system. Independently updatable plugins.', 'heading')
        self.text((48, 140), 'Shared trait contracts keep implementation changes local.', 'small', self.MUTED)

        # Preserve Host -> A -> B while new branches grow to the right.
        nodes = {
            'Host': (60, 310, None),
            'A': (270, 225, 'Host'), 'C': (270, 390, 'Host'),
            'B': (480, 200, 'A'), 'D': (480, 275, 'A'),
            'E': (480, 350, 'C'), 'F': (480, 425, 'C'),
            'G': (690, 180, 'B'), 'H': (690, 230, 'B'),
            'I': (690, 280, 'D'), 'J': (690, 330, 'E'),
            'K': (690, 380, 'F'), 'L': (690, 430, 'F'),
            'M': (960, 180, 'G'), 'N': (960, 230, 'H'),
            'O': (960, 280, 'I'), 'P': (960, 330, 'J'),
            'Q': (960, 380, 'K'), 'R': (960, 430, 'L'),
        }
        # First show one local release, then independent release histories in parallel.
        updates = {
            'B': (14.5, 2),
            'C': (17, 3), 'D': (17.15, 2), 'F': (17.25, 4),
            'G': (17.1, 3), 'I': (17.2, 4), 'J': (17, 2),
            'L': (17.15, 3), 'M': (17.25, 4), 'O': (17.1, 2),
            'P': (17.2, 3), 'Q': (17, 4), 'R': (17.25, 2),
        }
        zoom = self.progress(time, 11, 1.2)
        zoom = zoom*zoom*(3-2*zoom)
        paths = []
        for name, (x, y, parent) in nodes.items():
            if parent is None:
                continue
            px, py, _ = nodes[parent]
            points = ([(px+150, py), (x, y)] if py == y else
                      [(px+150, py), ((px+150+x)/2, py), ((px+150+x)/2, y), (x, y)])
            if name in ('A', 'B'):
                if zoom == 1:
                    self.line(points, self.BLUE if name == 'A' else self.PURPLE, 2)
            else:
                reveal = self.progress(time, 12.2+(x-270)/690, .55)
                if reveal > 0:
                    self.connection(points, self.BORDER, reveal, '')
                if reveal < 1:
                    continue
            paths.append(points)

        if zoom < 1:
            # Move and shrink the actual cards, then blend into compact tree nodes.
            current = []
            for name, old_x in [('Host', 60), ('A', 460), ('B', 860)]:
                x, y, _ = nodes[name]
                left = old_x+(x-old_x)*zoom
                top = 190+(y-23-190)*zoom
                width = 280+(150-280)*zoom
                height = 268+(46-268)*zoom
                current.append((left, top, width, height))
            for index in range(2):
                x, y, w, h = current[index]
                nx, ny, nw, nh = current[index+1]
                self.line([(x+w, y+h/2), (nx, ny+nh/2)], self.BLUE if index == 0 else self.PURPLE, 2)
            for (name, old_x), (x, y, w, h) in zip([('Host', 60), ('A', 460), ('B', 860)], current):
                crop = self.chain_image.crop((old_x, 190, old_x+280, 458))
                crop = crop.resize((round(w*self.SCALE), round(h*self.SCALE)), Image.Resampling.LANCZOS)
                compact = Image.new('RGB', crop.size, self.BACKGROUND)
                draw = ImageDraw.Draw(compact)
                accent = self.PURPLE if name == 'B' else self.BLUE
                draw.rounded_rectangle((0, 0, crop.width-1, crop.height-1),
                                       radius=10*self.SCALE, fill=self.PANEL,
                                       outline=accent, width=self.SCALE)
                label = 'Host' if name == 'Host' else f'Plugin {name}'
                draw.text((12*self.SCALE, crop.height/2-11*self.SCALE), label,
                          font=self.fonts['small'], fill=self.TEXT)
                if name != 'Host':
                    draw.text((crop.width-34*self.SCALE, crop.height/2-11*self.SCALE),
                              'v1', font=self.fonts['small'], fill=self.MUTED)
                crop = Image.blend(crop, compact, self.progress(zoom, .5, .5))
                self.image.paste(crop, (round(x*self.SCALE), round(y*self.SCALE)))
        else:
            for name, (x, y, parent) in nodes.items():
                reveal = 1 if name in ('Host', 'A', 'B') else self.progress(time, 12.2+(x-270)/690, .55)
                if reveal <= 0:
                    continue
                x += (1-reveal)*24
                started, target = updates.get(name, (self.SECONDS+1, 1))
                version = min(target, 1+int(max(0, time-started)/.6))
                changed = version > 1
                selected = started <= time < (16.7 if name == 'B' else 20)
                accent = {1: self.GREEN, 2: self.GREEN, 3: self.PURPLE, 4: self.BLUE}[version]
                color = accent if changed or selected else self.BORDER
                if name == 'Host':
                    color = self.BLUE
                elif name == 'A':
                    color = self.BLUE
                elif name == 'B' and not (selected or changed):
                    color = self.PURPLE
                if selected:
                    self.box((x-4, y-27, x+154, y+27), self.BACKGROUND, accent, 13, 2)
                self.box((x, y-23, x+150, y+23), self.PANEL, color, 10)
                label = 'Host' if name == 'Host' else f'Plugin {name}'
                self.text((x+12, y-11), label, 'small')
                if name != 'Host':
                    self.text((x+116, y-11), f'v{version}', 'small', accent if changed else self.MUTED)
                if selected:
                    # Local moving glints mark independent releases, separate from call paths.
                    phase = ((time-started)/.8) % 1
                    self.dot(x+12+126*phase, y+23, accent, 4)

        # Calls stop during the update story, so version changes do not depict hot swapping.
        if time >= 20:
            for index, points in enumerate(paths):
                if index % 3 == int(time-20) % 3:
                    self.pulse(points, ((time-20)*.65) % 1, self.GREEN)
        if time < 12.2:
            caption = 'A simple plugin chain grows into a complete system.'
        elif time < 14.5:
            caption = '18 plugins. One host. Each plugin is a separate native library.'
        elif time < 17:
            caption = 'Plugin B: v1 -> v2. Ship one update. Keep the other binaries.'
        elif time < 20:
            caption = 'Many plugins. Independent releases: v2, v3, v4. Same trait contracts.'
        else:
            caption = 'Independent releases. Local updates. One connected system.'
        self.box((48, 490, 1152, 542), self.PANEL)
        self.dot(70, 516, self.GREEN, 4)
        self.text((86, 504), caption, 'body')
        self.line([(48, 564), (1152, 564)], self.BORDER, 2)
        self.line([(48, 564), (48+1104*time/self.SECONDS, 564)], self.GREEN, 2)
        return self.image.resize((self.WIDTH, self.HEIGHT), Image.Resampling.LANCZOS)

    def frame(self, time):
        if time >= 11:
            return self.topology_frame(time)
        # Keep the original choreography while fitting phases into 5 and 6 seconds.
        elapsed = time
        time = time*8/5 if time < 5 else 8+(time-5)*10/6
        self.image = Image.new('RGB', (self.WIDTH*self.SCALE, self.HEIGHT*self.SCALE), self.BACKGROUND)
        self.draw = ImageDraw.Draw(self.image)
        second = time >= 8
        self.text((48, 30), 'TraitPort', 'title')
        self.text((212, 40), 'Rust traits. Native plugins.', 'body', self.MUTED)
        self.box((984, 32, 1152, 68), self.PANEL)
        self.text((1002, 40), '02 / COMPOSE' if second else '01 / CONNECT', 'small',
                  self.PURPLE if second else self.BLUE)
        title = 'A plugin can call another plugin.' if second else 'Your host calls a plugin through a trait.'
        self.text((48, 100), title, 'heading')
        self.text((48, 140), 'Load the library  /  Bind the interface  /  Call the implementation',
                  'small', self.MUTED)

        path_a = [(322, 328), (478, 328)]
        path_b = [(722, 396), (800, 396), (800, 328), (878, 328)]
        calling_a = 5 <= time < 7.4 or 12 <= time < 16.8
        calling_b = 12.9 <= time < 16.8
        self.card(60, 'Host', 'Executable binary', self.BLUE,
                  'Trait A bound' if time >= 4.4 else 'Waiting for implementation')
        self.interface(60, 296, 'requires Trait A', 'a.call(input)', self.BLUE, calling_a)
        self.text((80, 382), 'Your application code', 'small', self.MUTED)

        # Each library slides in from the right and settles before binding.
        if time >= 1.4:
            amount = self.progress(time, 1.4, 1.4)
            x = 460 + 780 * (1-amount)**3
            self.card(x, 'pluginA.so', 'Native shared library', self.BLUE,
                      'Loaded + bound' if time >= 4.4 else 'Loading library...')
            self.interface(x, 296, 'implements Trait A', 'PluginA::call', self.BLUE, calling_a)
            if second:
                self.interface(x, 364, 'requires Trait B', 'b.call(input)', self.PURPLE, calling_b)
            else:
                self.text((x+20, 382), 'Concrete Rust implementation', 'small', self.MUTED)
        if time >= 3.2:
            self.connection(path_a, self.BLUE, self.progress(time, 3.2, 1.2), 'Trait A')
        if time >= 8.5:
            amount = self.progress(time, 8.5, 1.4)
            x = 860 + 380 * (1-amount)**3
            self.card(x, 'pluginB.so', 'Native shared library', self.PURPLE,
                      'Loaded + bound' if time >= 11.5 else 'Loading library...')
            self.interface(x, 296, 'implements Trait B', 'PluginB::call', self.PURPLE, calling_b)
            self.text((x+20, 382), 'Concrete Rust implementation', 'small', self.MUTED)
        if time >= 10.3:
            self.connection(path_b, self.PURPLE, self.progress(time, 10.3, 1.2), 'Trait B')

        if 5 <= time < 7.4:
            phase = ((time-5) % 1.2) / 1.2
            self.pulse(path_a, phase, self.BLUE)
        if 12 <= time < 16.8:
            # A receives the call, invokes B, and returns the result to the host.
            phase = (time-12) % 2.4
            if phase < .65:
                self.pulse(path_a, phase/.65, self.BLUE)
            elif phase < .95:
                self.pulse([(600, 328), (600, 396)], (phase-.65)/.3, self.PURPLE)
            elif phase < 1.6:
                self.pulse(path_b, (phase-.95)/.65, self.PURPLE)
            elif phase < 2:
                self.pulse(list(reversed(path_b)), (phase-1.6)/.4, self.GREEN)
            else:
                self.pulse(list(reversed(path_a)), (phase-2)/.4, self.GREEN)

        if time < 1.4:
            caption = 'The host knows Trait A. Its implementation arrives at runtime.'
        elif time < 3.2:
            caption = 'Load pluginA.so into the host process.'
        elif time < 5:
            caption = 'Bind Trait A to the implementation exported by Plugin A.'
        elif time < 8:
            caption = 'Call Trait A. Plugin A executes the implementation.'
        elif time < 10.3:
            caption = 'Plugin A also acts as a caller: it loads pluginB.so.'
        elif time < 12:
            caption = 'Bind Trait B to the implementation exported by Plugin B.'
        else:
            caption = 'Host calls A. A calls B. Results return through the chain.'
        self.box((48, 490, 1152, 542), self.PANEL)
        self.dot(70, 516, self.PURPLE if second else self.BLUE, 4)
        self.text((86, 504), caption, 'body')
        self.line([(48, 564), (1152, 564)], self.BORDER, 2)
        self.line([(48, 564), (48+1104*elapsed/self.SECONDS, 564)], self.PURPLE if second else self.BLUE, 2)
        return self.image.resize((self.WIDTH, self.HEIGHT), Image.Resampling.LANCZOS)

    def save(self, output):
        output.parent.mkdir(parents=True, exist_ok=True)
        # One palette for every frame prevents color flicker during movement.
        samples = Image.new('RGB', (self.WIDTH, self.HEIGHT*2))
        samples.paste(self.frame(9), (0, 0))
        samples.paste(self.frame(20.5), (0, self.HEIGHT))
        palette = samples.quantize(colors=128).getpalette()
        palette_image = Image.new('P', (1, 1))
        palette_image.putpalette(palette)
        frames = [self.frame(index/self.FPS).quantize(
            palette=palette_image, dither=Image.Dither.NONE)
            for index in range(self.FPS*self.SECONDS)]
        frames[0].save(output, save_all=True, append_images=frames[1:],
                       duration=1000//self.FPS, loop=0, optimize=True, disposal=1)
        print(f'{output}: {output.stat().st_size:,} bytes')


if __name__ == '__main__':
    parser = ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=Path(__file__).resolve().parents[1] / 'assets/plugin-chain.gif')
    parser.add_argument('--font-dir', type=Path, default=Path('/usr/share/fonts/dejavu'))
    args = parser.parse_args()
    PluginAnimation(args.font_dir).save(args.output)
