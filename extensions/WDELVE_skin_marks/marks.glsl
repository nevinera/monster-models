// WDELVE_skin_marks: the marks drawn over a material, in GLSL ES 3.00 (WebGL 2). CC0.
//
// skin_mark(p, scale, style, a, b, seed, up) gives how much of a mark's color goes on at pattern
// point p, from 0 to 1. Mix the mark's color over the color under it by that much, and for
// cracks (style 16) mix color * 1.6 over the lit color too. README.md says what each input is.
//
// Styles: spots 1 round, 2 rosette, 3 dapple, 4 reticulated; patches 5 piebald, 6 mottled,
// 7 splash; stripes 8 tiger, 9 mackerel, 10 bands, 11 brindle, 12 dorsal, 13 angular, 14 tattoo;
// 15 seams; 16 cracks.

// A hash of a lattice cell, three numbers from 0 to 1.
vec3 skin_cell_hash(ivec3 c) {
    uvec3 v = uvec3(c) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v ^= v >> uvec3(16u);
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    return vec3(v & uvec3(0xffffu)) / 65535.0;
}

// Smooth value noise at p, from 0 to 1.
float skin_noise(vec3 p) {
    ivec3 i = ivec3(floor(p));
    vec3 f = fract(p);
    vec3 u = f * f * (3.0 - 2.0 * f);
    float n000 = skin_cell_hash(i).x;
    float n100 = skin_cell_hash(i + ivec3(1, 0, 0)).x;
    float n010 = skin_cell_hash(i + ivec3(0, 1, 0)).x;
    float n110 = skin_cell_hash(i + ivec3(1, 1, 0)).x;
    float n001 = skin_cell_hash(i + ivec3(0, 0, 1)).x;
    float n101 = skin_cell_hash(i + ivec3(1, 0, 1)).x;
    float n011 = skin_cell_hash(i + ivec3(0, 1, 1)).x;
    float n111 = skin_cell_hash(i + ivec3(1, 1, 1)).x;
    return mix(
        mix(mix(n000, n100, u.x), mix(n010, n110, u.x), u.y),
        mix(mix(n001, n101, u.x), mix(n011, n111, u.x), u.y),
        u.z);
}

// Three octaves of noise, from about 0 to 1.
float skin_fbm(vec3 p) {
    return 0.55 * skin_noise(p) + 0.3 * skin_noise(p * 2.03 + 17.0) + 0.15 * skin_noise(p * 4.1 + 31.0);
}

// A mask's edge smoothed over about a pixel: 1 inside where field is below 0.
float skin_inside(float field) {
    float edge = max(fwidth(field), 0.01);
    return 1.0 - smoothstep(-edge, edge, field);
}

// The nearest and second nearest distances to cell middles, the nearest's hash and the way from
// it, over the 27 cells round q; cover of the cells hold a place.
struct SkinCells {
    float f1;
    float f2;
    vec3 h;
    vec3 toward;
};

SkinCells skin_cells(vec3 q, float cover) {
    ivec3 home = ivec3(floor(q));
    SkinCells o = SkinCells(1.0e3, 1.0e3, vec3(0.0), vec3(0.0));
    for (int dx = -1; dx <= 1; dx++) {
        for (int dy = -1; dy <= 1; dy++) {
            for (int dz = -1; dz <= 1; dz++) {
                ivec3 c = home + ivec3(dx, dy, dz);
                vec3 h = skin_cell_hash(c);
                if (fract(h.x * 7.31 + h.y * 3.17) >= cover) {
                    continue;
                }
                vec3 middle = vec3(c) + 0.25 + 0.5 * h;
                float d = length(q - middle);
                if (d < o.f1) {
                    o.f2 = o.f1;
                    o.f1 = d;
                    o.h = h;
                    o.toward = q - middle;
                } else if (d < o.f2) {
                    o.f2 = d;
                }
            }
        }
    }
    return o;
}

// The ways a stripe runs at q, along it and across it, by its way (0 lengthwise, 1 up the body,
// 2 slanting).
vec2 skin_axes(vec3 q, float across) {
    if (across == 1.0) {
        return vec2(q.y, q.z);
    } else if (across == 2.0) {
        return vec2(q.z + q.y, q.x);
    }
    return vec2(q.z, q.y);
}

// Bands of sharp chevrons, broken into straight-edged pieces, some doubled by a thin line.
float skin_angular(vec3 q, float along, float other, float width, float broken) {
    float zig = abs(fract(other * 0.6 + q.x * 0.35) - 0.5) * 2.0;
    float u = along + zig * 0.9;
    float band = floor(u);
    float into = u - band;
    float piece = floor(other * 0.6 + q.x * 0.35);
    vec3 h = skin_cell_hash(ivec3(int(band), int(piece), 3));
    float on = skin_inside(abs(into - 0.5) - width * 0.5);
    on = max(on, skin_inside(abs(into - 0.5 - width * 0.9) - width * 0.12) * step(0.5, h.y));
    return on * step(broken, h.x);
}

// A band width wide at the middle of each whole step of u.
float skin_line_at(float u, float width) {
    return skin_inside(abs(fract(u) - 0.5) - width * 0.5);
}

// A tattoo's motif, picked by the seed: its share at q, and its average.
vec2 skin_motif(vec3 q, vec4 by) {
    vec3 pick = skin_cell_hash(ivec3(int(by.w), 41, 5));
    vec3 more = skin_cell_hash(ivec3(int(by.w), 43, 9));
    int motif = min(int(pick.x * 8.0), 7);
    float across = floor(by.z / 10.0);
    float width = clamp(by.y * (0.7 + 0.7 * pick.y), 0.04, 0.6);
    float broken = clamp((by.z - across * 10.0) * (0.5 + pick.z), 0.0, 0.85);
    vec2 ax = skin_axes(q, floor(more.x * 3.0));
    float along = ax.x;
    float other = ax.y;
    if (motif == 0) {
        // Chevrons.
        return vec2(skin_angular(q, along, other, width, broken), width * 0.6);
    } else if (motif == 1) {
        // Whorls: spirals coiling in from a ring, some places bare.
        SkinCells c = skin_cells(q * 0.6, 0.75);
        float turn = atan(c.toward.y, c.toward.z + c.toward.x * 0.5) / 6.2832;
        float coil = c.h.y < 0.5 ? -1.0 : 1.0;
        float on = skin_line_at(c.f1 * 3.2 + turn * coil, width * 1.2) * skin_inside(c.f1 - 0.5);
        return vec2(on, width * 0.35);
    } else if (motif == 2) {
        // Ruled lines: thin straight lines in threes, gaps between the sets, some cut short.
        float u = along * 2.0;
        float group = floor(u / 4.0);
        float on = skin_line_at(u, width * 0.7) * step(fract(u / 4.0), 0.74);
        bool cut = skin_noise(vec3(group * 2.3, other * 0.7, q.x * 0.7)) < broken;
        return vec2(cut ? 0.0 : on, width * 0.4);
    } else if (motif == 3) {
        // Little shapes: diamonds, triangles and squares, each alone, scattered in rows.
        SkinCells c = skin_cells(q * 1.1, 0.85 - broken * 0.3);
        vec3 d = c.toward;
        float r = 0.2 + width * 0.3;
        float f = abs(d.x) + abs(d.y) + abs(d.z) - r * 1.3;
        if (c.h.z > 0.66) {
            f = max(max(abs(d.x), abs(d.y)), abs(d.z)) - r;
        } else if (c.h.z > 0.33) {
            f = max(abs(d.z + d.x) * 0.87 + d.y * 0.5, -d.y) - r * 0.6;
        }
        return vec2(skin_inside(f), 0.15);
    } else if (motif == 4) {
        // Waves: smooth wavy lines, side by side.
        float u = along * 1.3 + 0.35 * sin(other * 3.0 + q.x * 1.7);
        bool cut = skin_noise(vec3(floor(u) * 3.1, other * 0.5, q.x * 0.5)) < broken * 0.8;
        return vec2(cut ? 0.0 : skin_line_at(u, width), width * 0.6);
    } else if (motif == 5) {
        // Solid blocks: great straight-edged areas filled, with a thin bare seam between.
        SkinCells c = skin_cells(q * 0.9, 1.0);
        float filled = c.h.y < 0.12 + 0.2 * (1.0 - broken) ? 1.0 : 0.0;
        return vec2(filled * (1.0 - skin_inside(c.f2 - c.f1 - 0.05)), 0.4);
    } else if (motif == 6) {
        // A grid: squares of lines, some squares left out.
        float a = along * 1.2;
        float b = (other + q.x * 0.5) * 1.2;
        float on = max(skin_line_at(a, width * 0.6), skin_line_at(b, width * 0.6));
        vec3 h = skin_cell_hash(ivec3(int(floor(a)), int(floor(b)), 17));
        return vec2(on * step(broken * 1.2, h.x), width * 0.6);
    }
    // Rows of dots, each row a little along from the last, some rows left out.
    float u = along * 1.6;
    float row = floor(u);
    float v = (other + q.x * 0.5) * 2.4 + row * 0.5;
    float d = length(vec2(fract(u) - 0.5, (fract(v) - 0.5) * 0.66));
    vec3 h = skin_cell_hash(ivec3(int(row), 23, 5));
    return vec2(skin_inside(d - 0.08 - width * 0.3) * step(broken, h.x), 0.2);
}

// Tattoos: a motif, with a share of creatures (by the seed) wearing it only in a few patches.
vec2 skin_tattoo(vec3 q, vec4 b) {
    float seldom = floor(b.y / 2.0);
    vec4 by = vec4(b.x, b.y - seldom * 2.0, b.z, b.w);
    bool lucky = skin_cell_hash(ivec3(int(by.w), 47, 3)).x * 10.0 >= seldom;
    vec2 t = skin_motif(q, by);
    if (lucky) {
        return t;
    }
    float spot = smoothstep(0.66, 0.7, skin_noise(q * 0.35 + vec3(by.w * 0.37, 0.0, 0.0)));
    return vec2(t.x * spot, t.y * 0.15);
}

// Where q is against the nearest edge between two cells: how far across it (signed), how far
// along it, and 1 where there's an edge near at all.
vec3 skin_edge(vec3 q) {
    ivec3 home = ivec3(floor(q));
    vec3 m1 = vec3(0.0);
    vec3 m2 = vec3(0.0);
    float d1 = 1.0e3;
    float d2 = 1.0e3;
    for (int dx = -1; dx <= 1; dx++) {
        for (int dy = -1; dy <= 1; dy++) {
            for (int dz = -1; dz <= 1; dz++) {
                ivec3 c = home + ivec3(dx, dy, dz);
                vec3 middle = vec3(c) + 0.25 + 0.5 * skin_cell_hash(c);
                float d = length(q - middle);
                if (d < d1) {
                    d2 = d1;
                    m2 = m1;
                    d1 = d;
                    m1 = middle;
                } else if (d < d2) {
                    d2 = d;
                    m2 = middle;
                }
            }
        }
    }
    vec3 n = normalize(m2 - m1);
    vec3 from_mid = q - (m1 + m2) * 0.5;
    float across = dot(from_mid, n);
    vec3 side = normalize(cross(n, normalize(vec3(0.31, 1.0, 0.17))));
    return vec3(across, dot(from_mid, side), d2 < 1.0e3 ? 1.0 : 0.0);
}

// How much of a mark's color goes on at pattern point p_in (0 to 1), blurred to its average
// where the pattern is smaller than pixels. up is the rest normal's y.
float skin_mark(vec3 p_in, float scale, int style, float a, float b, float seed, float up) {
    if (style < 1 || scale <= 0.0) {
        return 0.0;
    }
    vec4 by = vec4(float(style), a, b, mod(seed, 997.0));
    vec3 p = p_in + skin_cell_hash(ivec3(int(by.w), 7, 13)) * 97.0;
    vec3 q = p / scale;
    float blur = length(fwidth(q));
    float far = smoothstep(0.25, 0.6, blur);
    float m = 0.0;
    float average = 0.3;
    if (style == 1) {
        SkinCells c = skin_cells(q, by.y);
        m = skin_inside(c.f1 - (0.3 + 0.14 * c.h.z));
        average = by.y * 0.4;
    } else if (style == 2) {
        // A broken dark ring round a tinted middle.
        SkinCells c = skin_cells(q, by.y);
        float r = 0.4 + 0.1 * c.h.z;
        float ang = atan(c.toward.y, c.toward.z + c.toward.x);
        float broken = step(0.42, skin_noise(vec3(ang * 1.6, c.h.x * 9.0, c.h.y * 9.0)));
        float ring = skin_inside(abs(c.f1 - r * 0.78) - r * 0.2) * broken;
        m = max(ring, 0.3 * skin_inside(c.f1 - r * 0.6));
        average = by.y * 0.35;
    } else if (style == 3) {
        // Soft pale spots of many sizes.
        SkinCells c = skin_cells(q, min(by.y * 1.4, 0.98));
        m = (1.0 - smoothstep(0.12 + 0.2 * c.h.z, 0.3 + 0.2 * c.h.z, c.f1)) * 0.85;
        average = by.y * 0.4;
    } else if (style == 4) {
        // Patches packed close, parted by narrow lines of the ground color.
        SkinCells c = skin_cells(q * 0.8, 1.0);
        m = 1.0 - skin_inside(c.f2 - c.f1 - 0.2);
        average = 0.75;
    } else if (style == 5 || style == 7) {
        vec3 w = q;
        if (style == 7) {
            // A splash runs down the sides in great sweeps.
            w = vec3(q.x * 0.6, q.y * 0.45, q.z * 0.8);
        }
        float n = skin_fbm(w + 0.4 * vec3(skin_noise(w * 1.7), skin_noise(w * 1.7 + 5.0), 0.0));
        m = skin_inside(0.5 + (0.5 - by.y) * 0.55 - n);
        average = by.y;
    } else if (style == 6) {
        float n = skin_fbm(q * 2.2) + 0.25 * skin_noise(q * 9.0);
        m = skin_inside(0.62 + (0.5 - by.y) * 0.5 - n);
        average = by.y * 0.8;
    } else if (style >= 8 && style <= 11) {
        float across = floor(by.z / 10.0);
        float broken = by.z - across * 10.0;
        float along = q.z;
        float other = q.y;
        if (across == 1.0) {
            along = q.y;
            other = q.z;
        } else if (across == 2.0) {
            along = q.z + q.y;
            other = q.x;
        }
        float width = by.y;
        float u = along;
        if (style == 8) {
            // Tiger: bands warped, thick and thin, tapering off and breaking, forking, and
            // thinning toward the belly.
            u += 1.4 * (skin_fbm(vec3(q.x * 0.5, other * 0.35, along * 0.25)) - 0.5) * 2.0;
            width *= (0.45 + 1.1 * skin_fbm(q * 0.6 + 3.0)) * (0.55 + 0.45 * smoothstep(-0.6, 0.6, up));
        } else if (style == 9) {
            // Mackerel: fine close stripes, gently waving.
            u = along * 1.7 + 0.3 * sin(other * 2.6 + q.x * 1.3);
            width *= 0.7;
        } else if (style == 11) {
            // Brindle: many fine faint streaks.
            u = along * 2.6 + 1.2 * (skin_fbm(q * 1.3) - 0.5) * 2.0;
            width *= 0.9 + 0.6 * skin_noise(q * 4.0);
        }
        float band = floor(u);
        float into = u - band;
        float on = skin_inside(abs(into - 0.5) - width * 0.5);
        if (broken > 0.0 && skin_noise(vec3(band * 3.1, other * 1.3, q.x)) < broken * 1.4) {
            on = 0.0;
        }
        if (style == 11) {
            on *= 0.55;
        }
        m = on;
        average = width * (style == 11 ? 0.45 : 0.8);
    } else if (style == 12) {
        // One stripe down the middle of the back.
        m = skin_inside(abs(p_in.x) / scale - by.y * 1.5) * smoothstep(0.1, 0.5, up);
        average = 0.0;
    } else if (style == 13) {
        float across = floor(by.z / 10.0);
        vec2 ax = skin_axes(q, across);
        m = skin_angular(q, ax.x, ax.y, by.y, by.z - across * 10.0);
        average = by.y * (1.0 - by.z + across * 10.0) * 0.8;
    } else if (style == 14) {
        vec2 t = skin_tattoo(q, by);
        m = t.x;
        average = t.y;
    } else if (style == 15) {
        // Seams: skin sewn back together from pieces, each piece's edge a thin line, short
        // stitches across it.
        vec3 e = skin_edge(q);
        float line = skin_inside(abs(e.x) - by.y * 0.22);
        float stitch = skin_inside(abs(e.x) - by.y) * skin_inside(abs(fract(e.y * 3.0) - 0.5) - 0.12);
        m = max(line * 0.45, stitch) * e.z;
        average = by.y * 0.2;
    } else if (style == 16) {
        // Cracks: skin split along warped edges, some edges whole.
        vec3 w = q + 0.35 * vec3(skin_noise(q * 1.9), skin_noise(q * 1.9 + 7.0), skin_noise(q * 1.9 + 13.0));
        vec3 e = skin_edge(w);
        float open = step(by.z, skin_cell_hash(ivec3(floor(w * 0.5))).x);
        m = skin_inside(abs(e.x) - by.y * (0.25 + 0.2 * skin_noise(w * 6.0))) * open * e.z;
        average = by.y * 0.15;
    }
    return mix(m, average, far);
}
