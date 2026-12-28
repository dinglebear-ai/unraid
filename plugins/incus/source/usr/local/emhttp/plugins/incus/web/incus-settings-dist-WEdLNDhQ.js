var e = class e extends Error {
	line;
	column;
	codeblock;
	constructor(e, t) {
		let [n, r] = (
		// node_modules/smol-toml/dist/error.js
		function(e, t) {
			let n = e.slice(0, t).split(/\r?\n/);
			return [n.length, n.pop().length + 1];
		})(t.toml, t.ptr), i = function(e, t, n) {
			let r = e.split(/\r?\n/), i = "", a = (Math.log10(t + 1) | 0) + 1;
			for (let e = t - 1; e <= t + 1; e++) {
				let o = r[e - 1];
				o && (i += e.toString().padEnd(a, " "), i += ":  ", i += o, i += "\n", e === t && (i += " ".repeat(a + n + 2), i += "^\n"));
			}
			return i;
		}(t.toml, n, r);
		super(`Invalid TOML document: ${e}

${i}`, t), this.line = n, this.column = r, this.codeblock = i;
	}
	static x(t, n, r) {
		throw new e(t, {
			toml: n.s,
			ptr: r ?? n.p
		});
	}
};
// node_modules/smol-toml/dist/primitive.js
function t(t) {
	let n = t.p, r = t.s.charCodeAt(t.p++), i = r, a = r === 39, o = r === t.s.charCodeAt(t.p) && r === t.s.charCodeAt(t.p + 1);
	o && ((r = t.s.charCodeAt(t.p += 2)) === 10 ? t.p++ : r === 13 && t.s.charCodeAt(t.p + 1) === 10 && (t.p += 2));
	let s = "", c = t.p, l = 0;
	for (; t.p < t.s.length; t.p++) if (r = t.s.charCodeAt(t.p), o && (r === 10 || r === 13 && t.s.charCodeAt(t.p + 1) === 10)) l &&= 3;
	else if (r < 32 && r !== 9 || r === 127) e.x("control characters are not allowed in strings", t);
	else if ((!l || l === 3) && r === i && (!o || t.s.charCodeAt(t.p + 1) === i && t.s.charCodeAt(t.p + 2) === i)) {
		if (o && (t.s.charCodeAt(t.p + 3) === i && t.p++, t.s.charCodeAt(t.p + 3) === i && t.p++), !l) {
			let e = t.s.slice(c, t.p);
			s = s ? s + e : e;
		}
		return t.p += o ? 3 : 1, s;
	} else if (!l) !a && r === 92 && (s += t.s.slice(c, c = t.p), l = 1);
	else if (l === 1) {
		if (r === 120 || r === 117 || r === 85) {
			let n = t.p++ - 1, i = 0, a = r === 120 ? 2 : r === 117 ? 4 : 8;
			for (let n = 0; n < a; n++, t.p++) {
				let n = t.s.charCodeAt(t.p), r = n >= 48 && n <= 57 ? n - 48 : n >= 65 && n <= 70 ? n - 65 + 10 : n >= 97 && n <= 102 ? n - 97 + 10 : -1;
				r < 0 && e.x("invalid non-hex character in unicode escape", t), i = i << 4 | r;
			}
			(i < 0 || i > 1114111 || i >= 55296 && i <= 57343) && e.x("invalid unicode escape", t, n), s += String.fromCodePoint(i), c = t.p--, l = 0;
		} else o && (r === 32 || r === 9) ? l = 2 : (r === 98 ? s += "\b" : r === 116 ? s += "	" : r === 110 ? s += "\n" : r === 102 ? s += "\f" : r === 114 ? s += "\r" : r === 101 ? s += "\x1B" : r === 34 ? s += "\"" : r === 92 ? s += "\\" : e.x("unrecognised escape sequence", t), c = t.p + 1, l = 0);
	} else r !== 32 && r !== 9 && (l === 2 && e.x("invalid escape: only line-ending whitespace may be escaped", t, c), l = +(!a && r === 92), c = t.p);
	e.x("unfinished string", t, n);
}
// node_modules/smol-toml/dist/date.js
var n = /^(\d{4}-\d{2}-\d{2})?[Tt ]?(?:(\d{2}):\d{2}(?::\d{2}(?:\.\d+)?)?)?(Z|z|[-+]\d{2}:\d{2})?$/i, r = class e extends Date {
	#e = !1;
	#t = !1;
	#n = null;
	constructor(e, t, r) {
		let i = !0, a = !0, o = "Z", s;
		if (typeof e == "string") {
			if (t) e: {
				if (t < 3) {
					if (+e.slice(11, 13) > 23) {
						e = "";
						break e;
					}
					t === 2 ? (o = null, e += "Z") : (s = e.charCodeAt(e.length - 1)) !== 90 && s !== 122 && (o = e.slice(e.length - 6)), r && (e = e.slice(0, 10) + "T" + e.slice(11));
				} else t === 4 && (e = +e.slice(0, 2) > 23 ? "" : `0000-01-01T${e}Z`);
				i = t !== 4, a = t !== 3;
			}
			else {
				let t = e.match(n);
				t ? (t[1] || (i = !1, e = `0000-01-01T${e}`), (a = !!t[2]) && e[10] === " " && (e = e.replace(" ", "T")), t[2] && +t[2] > 23 ? e = "" : !(o = t[3] || null) && a && (e += "Z")) : e = "";
			}
		}
		super(e), isNaN(this.getTime()) || (this.#e = i, this.#t = a, this.#n = o);
	}
	isDateTime() {
		return this.#e && this.#t;
	}
	isLocal() {
		return !this.#e || !this.#t || !this.#n;
	}
	isDate() {
		return this.#e && !this.#t;
	}
	isTime() {
		return this.#t && !this.#e;
	}
	isValid() {
		return this.#e || this.#t;
	}
	toISOString() {
		let e = super.toISOString();
		if (this.isDate()) return e.slice(0, 10);
		if (this.isTime()) return e.slice(11, 23);
		if (this.#n === null) return e.slice(0, -1);
		if (this.#n === "Z" || this.#n === "z") return e;
		let t = this.#n.slice(1, 3) * 60 + +this.#n.slice(4, 6);
		return t = this.#n[0] === "-" ? t : -t, (/* @__PURE__ */ new Date(this.getTime() - t * 6e4)).toISOString().slice(0, -1) + this.#n;
	}
	static wrapAsOffsetDateTime(t, n = "Z") {
		let r = new e(t);
		return r.#n = n, r;
	}
	static wrapAsLocalDateTime(t) {
		let n = new e(t);
		return n.#n = null, n;
	}
	static wrapAsLocalDate(t) {
		let n = new e(t);
		return n.#t = !1, n.#n = null, n;
	}
	static wrapAsLocalTime(t) {
		let n = new e(t);
		return n.#e = !1, n.#n = null, n;
	}
};
// node_modules/smol-toml/dist/extract.js
function i(e, t = 10) {
	return t === 16 ? e > 47 && e < 58 || e > 64 && e < 71 || e > 96 && e < 103 : e > 47 && e < 48 + t;
}
function a(e, t) {
	return e === 32 || e === 9 || e === 10 || e === 13 || t && (e === t || e === 44) || e === 35;
}
function o(n, r) {
	let a = n.p, c = n.s.charCodeAt(n.p);
	if (c === 91 || c === 123) {
		n.d-- || e.x("document contains excessively nested structures. aborting.", n);
		let t = c === 91 ? function(t) {
			let n = t.p++, r = [], i;
			for (; t.p < t.s.length;) {
				if (f(t), (i = t.s.charCodeAt(t.p)) === 93) return t.p++, r;
				if (r.push(o(t, 93)), f(t), (i = t.s.charCodeAt(t.p++)) === 93) return r;
				i !== 44 && e.x("expected comma or end of structure", t, t.p - 1);
			}
			e.x("unfinished array", t, n);
		}(n) : function(t) {
			let n = t.p++, r = Object.create(null), i = /* @__PURE__ */ new Set(), a;
			for (; t.p < t.s.length;) {
				if (f(t), (a = t.s.charCodeAt(t.p)) === 125) return t.p++, r;
				let n, s = r, c = !1, l = t.p, u = p(t);
				for (let r = 0; r < u.length; r++) {
					r && (s = c ? s[n] : s[n] = Object.create(null)), n = u[r], (c = Object.hasOwn(s, n)) && (typeof s[n] != "object" || i.has(s[n])) && e.x("trying to redefine an already defined value", t, l);
					let a = n === "__proto__";
					if (t.uk && (a || n === "constructor")) {
						s = t.uk !== 1 && e.x("document contains an unsafe property", t, l);
						break;
					}
					!c && a && Object.defineProperty(s, n, {
						enumerable: !0,
						configurable: !0,
						writable: !0
					});
				}
				c && e.x("trying to redefine an already defined value", t, l), f(t, !0, !0);
				let d = o(t, 125);
				if (s && typeof (s[n] = d) == "object" && i.add(d), f(t), (a = t.s.charCodeAt(t.p++)) === 125) return r;
				a !== 44 && e.x("expected comma or end of structure", t, t.p - 1);
			}
			e.x("unfinished table", t, n);
		}(n);
		return n.d++, t;
	}
	return c === 34 || c === 39 ? t(n) : c === 116 ? ((n.s.charCodeAt(++n.p) !== 114 || n.s.charCodeAt(++n.p) !== 117 || n.s.charCodeAt(++n.p) !== 101) && e.x("invalid value", n, a), n.p++, !0) : c === 102 ? ((n.s.charCodeAt(++n.p) !== 97 || n.s.charCodeAt(++n.p) !== 108 || n.s.charCodeAt(++n.p) !== 115 || n.s.charCodeAt(++n.p) !== 101) && e.x("invalid value", n, a), n.p++, !1) : c === 43 || c === 45 ? s(n, n.p, n.s.charCodeAt(++n.p), 44 - c, r) : n.s.charCodeAt(n.p + 4) === 45 && n.s.charCodeAt(n.p + 7) === 45 ? function(t, n, r) {
		let a = t.p++, o;
		if (!i(n) || !i(t.s.charCodeAt(t.p++)) || !i(t.s.charCodeAt(t.p++)) || !i(t.s.charCodeAt(t.p++))) return s(t, t.p = a, n, 0, r);
		if (t.p += 5, i(t.s.charCodeAt(t.p++)) || e.x("invalid date-time: date part is malformed", t, a), t.p >= t.s.length || ((n = t.s.charCodeAt(t.p)) !== 32 || (o = !0, !i(t.s.charCodeAt(t.p + 1)))) && n !== 84 && n !== 116) return u(t, t.s.slice(a, t.p), 3, !1, a);
		if (t.s.charCodeAt(t.p += 3) !== 58 && e.x("invalid date-time: time part is malformed", t, a), t.s.charCodeAt(t.p += 3) === 58 && (t.p += 3), t.s.charCodeAt(t.p) === 46) for (; i(t.s.charCodeAt(++t.p)););
		if (n = t.s.charCodeAt(t.p)) {
			if (n === 90 || n === 122) return u(t, t.s.slice(a, ++t.p), 1, o, a, "[+00:00]");
			if (n === 43 || n === 45) return u(t, t.s.slice(a, t.p += 6), 1, o, a, !t.ld && "[" + t.s.slice(t.p - 6, t.p) + "]");
		}
		return u(t, t.s.slice(a, t.p), 2, o, a);
	}(n, c, r) : n.s.charCodeAt(n.p + 2) === 58 ? function(e, t, n) {
		let r = e.p;
		if (!i(t) || !i(e.s.charCodeAt(++e.p))) return s(e, --e.p, t, 0, n);
		if (e.s.charCodeAt(e.p += 4) === 58 && (e.p += 3), e.s.charCodeAt(e.p) === 46) for (; i(e.s.charCodeAt(++e.p)););
		return u(e, e.s.slice(r, e.p), 4, !1, r);
	}(n, c, r) : s(n, n.p, c, 0, r);
}
function s(t, n, r, o, s) {
	let u = r, d = 0, f = !1;
	if (u === 105) return (t.s.charCodeAt(++t.p) !== 110 || t.s.charCodeAt(++t.p) !== 102) && e.x("invalid value", t, n), t.p++, (o || 1) / 0;
	if (u === 110) return (t.s.charCodeAt(++t.p) !== 97 || t.s.charCodeAt(++t.p) !== 110) && e.x("invalid value", t, n), t.p++, NaN;
	if (u === 48) {
		if (++t.p >= t.s.length || a(u = t.s.charCodeAt(t.p), s)) return t.bi === !0 ? 0n : 0;
		if (!o) {
			if (u === 120) return c(t, n, 16, s);
			if (u === 98) return c(t, n, 2, s);
			if (u === 111) return c(t, n, 8, s);
		}
		u === 46 ? d = 2 : u === 101 || u === 69 ? d = 4 : e.x("illegal leading zero", t, n);
	} else i(u) || e.x("invalid value", t, n);
	for (; ++t.p < t.s.length && (u = t.s.charCodeAt(t.p), !a(u, s));) d ||= 1, u === 95 ? (d & 1 || e.x("illegal underscore", t), d += 11, f = !0) : d === 1 && u === 46 ? d = 2 : (d === 1 || d === 3) && (u === 101 || u === 69) ? d = 4 : d === 4 && (u === 43 || u === 45) ? d = 6 : i(u) ? d > 9 ? d -= 11 : d & 1 || d++ : e.x("illegal character in numeric literal", t);
	if (!d) {
		let e = (r - 48) * (o || 1);
		return t.bi === !0 ? BigInt(e) : e;
	}
	d & 1 || e.x("unfinished numeric value", t, n);
	let p = t.s.slice(n, t.p);
	return f && (p = p.replaceAll("_", "")), d > 1 ? parseFloat(p) : l(t, p, 10, n);
}
function c(t, n, r, o) {
	let s, c = 1;
	for (; ++t.p < t.s.length && (s = t.s.charCodeAt(t.p), !a(s, o));) s === 95 ? (c & 1 && e.x("illegal underscore", t), c = 3) : i(s, r) ? c & 1 && c-- : e.x("illegal character in numeric literal", t);
	c & 1 && e.x("unfinished numeric value", t);
	let u = t.s.slice(n + 2, t.p);
	return c && (u = u.replaceAll("_", "")), l(t, u, r, n);
}
function l(t, n, r, i) {
	if (t.bi !== !0) e: {
		let a = parseInt(n, r);
		if (!Number.isSafeInteger(a)) {
			if (t.bi) break e;
			e.x("integer value cannot be represented losslessly", t, i);
		}
		return a;
	}
	return BigInt(r === 10 ? n : (r === 2 ? "0b" : r === 8 ? "0o" : "0x") + n);
}
function u(t, n, i, a, o, s) {
	if (t.ld) {
		let s = new r(n, i, a);
		return s.isValid() || e.x("invalid date", t, o), s;
	}
	try {
		switch (s && (n += s), i) {
			case 1: return Temporal.ZonedDateTime.from(n);
			case 2: return Temporal.PlainDateTime.from(n);
			case 3: return Temporal.PlainDate.from(n);
			case 4: return Temporal.PlainTime.from(n);
		}
	} catch (n) {
		e.x(n instanceof Error ? n.message : "" + n, t, o);
	}
}
// node_modules/smol-toml/dist/util.js
function d(t) {
	for (; t.p < t.s.length; t.p++) {
		let n = t.s.charCodeAt(t.p);
		if (n === 10) break;
		if (n === 13 && t.s.charCodeAt(t.p + 1) === 10) {
			t.p++;
			break;
		}
		(n < 32 && n !== 9 || n === 127) && e.x("control characters are not allowed in comments", t);
	}
}
function f(e, t, n) {
	let r;
	for (; e.p < e.s.length;) {
		for (; e.p < e.s.length && ((r = e.s.charCodeAt(e.p)) === 32 || r === 9 || !t && (r === 10 || r === 13 && e.s.charCodeAt(e.p + 1) === 10));) e.p++;
		if (n || r !== 35) break;
		d(e);
	}
}
// node_modules/smol-toml/dist/struct.js
function p(n, r = 61) {
	let i, a = 0, o = [], s, c = n.s.charCodeAt(i = n.p);
	do
		if (c === r) return a || e.x("unexpected end of key", n), a === 1 && o.push(n.s.slice(s, n.p)), n.p++, o;
		else c === 46 ? (a || e.x("illegal empty bare key", n), a === 1 && o.push(n.s.slice(s, n.p)), a = 0) : !a && (c === 34 || c === 39) ? (c === n.s.charCodeAt(n.p + 1) && c === n.s.charCodeAt(n.p + 2) && e.x("illegal quoted key: multiline strings are not allowed", n), o.push(t(n)), a = 2, n.p--) : c === 32 || c === 9 ? a === 1 && (o.push(n.s.slice(s, n.p)), a = 2) : a === 2 || c < 48 && c !== 45 || c > 57 && c < 65 || c > 90 && c < 97 && c !== 95 || c > 122 ? e.x("illegal character in key", n) : a || (a = 1, s = n.p);
	while (c = n.s.charCodeAt(++n.p));
	e.x("incomplete key-value: cannot find end of key", n, i);
}
// node_modules/smol-toml/dist/parse.js
function m(e, t, n, r, i) {
	let a = n, o = r, s, c = !1, l;
	for (let n = 0; n < t.length; n++) {
		if (n) {
			if (a = c ? a[s] : a[s] = Object.create(null), o = (l = o[s]).c, i === 0 && (l.t === 1 || l.t === 2)) return null;
			if (l.t === 2) {
				let e = a.length - 1;
				a = a[e], o = o[e].c;
			}
		}
		if (s = t[n], (c = Object.hasOwn(a, s)) && o[s]?.t === 0 && o[s]?.d) return null;
		if (!c) {
			let r = s === "__proto__";
			if (e.uk && (r || s === "constructor")) return !1;
			r && (Object.defineProperty(a, s, {
				enumerable: !0,
				configurable: !0,
				writable: !0
			}), Object.defineProperty(o, s, {
				enumerable: !0,
				configurable: !0,
				writable: !0
			})), o[s] = {
				t: n < t.length - 1 && i === 2 ? 3 : i,
				d: !1,
				i: 0,
				c: Object.create(null)
			};
		}
	}
	if ((l = o[s]).t !== i && (i !== 1 || l.t !== 3) || (i === 2 && (l.d || (l.d = !0, a[s] = []), a[s].push(a = Object.create(null)), l.c[l.i++] = l = {
		t: 1,
		d: !1,
		i: 0,
		c: Object.create(null)
	}), l.d)) return null;
	if (l.d = !0, i === 1) a = c ? a[s] : a[s] = Object.create(null);
	else if (i === 0 && c) return null;
	return [
		s,
		a,
		l.c
	];
}
function h(t, n, r) {
	(n === null || t.uk === 2) && e.x(n === null ? "trying to redefine an already defined table or value" : "document contains an unsafe property", t, r);
}
function g(t, n = {}) {
	let r = {
		s: t,
		p: 0,
		d: n.maxDepth ?? 1e3,
		bi: n.integersAsBigInt ?? !1,
		ld: n.useLegacyDate ?? !0,
		uk: n.unsafeKeyBehaviour === "throw" ? 2 : +(n.unsafeKeyBehaviour === "drop")
	}, i = Object.create(null), a = Object.create(null), s, c = !1, l = i, u = a;
	for (t.charCodeAt(0) === 65279 && r.p++, f(r); r.p < t.length;) {
		if (t.charCodeAt(r.p) === 91) {
			let n = t.charCodeAt(++r.p) === 91;
			s = r.p += +n, c = !1;
			let o = p(r, 93);
			n && (t.charCodeAt(r.p) !== 93 && e.x("expected end of table array declaration", r), r.p++);
			let d = m(r, o, i, a, n ? 2 : 1);
			d ? (u = d[2], l = d[1]) : (h(r, d, s), c = !0);
		} else {
			s = r.p;
			let e = m(r, p(r), l, u, 0);
			!e && !c && h(r, e, s), f(r, !0, !0);
			let t = o(r, void 0);
			e && !c && (e[1][e[0]] = t);
		}
		f(r, !0), r.p < t.length && (s = t.charCodeAt(r.p)) !== 10 && (s !== 13 || t.charCodeAt(r.p + 1) !== 10) && e.x("each key-value declaration must be followed by an end-of-line", r), f(r);
	}
	return i;
}
"".isWellFormed;
export { g as parse };
