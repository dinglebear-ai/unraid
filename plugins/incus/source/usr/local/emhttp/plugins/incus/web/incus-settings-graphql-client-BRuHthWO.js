// node_modules/@vue/shared/dist/shared.esm-bundler.js
// @__NO_SIDE_EFFECTS__
function e(e) {
	let t = /* @__PURE__ */ Object.create(null);
	for (let n of e.split(",")) t[n] = 1;
	return (e) => e in t;
}
var T = {}, se = [], fe = () => {}, i = () => !1, a = (e) => e.charCodeAt(0) === 111 && e.charCodeAt(1) === 110 && (e.charCodeAt(2) > 122 || e.charCodeAt(2) < 97), o = (e) => e.startsWith("onUpdate:"), s = Object.assign, c = (e, t) => {
	let n = e.indexOf(t);
	n > -1 && e.splice(n, 1);
}, l = Object.prototype.hasOwnProperty, u = (e, t) => l.call(e, t), d = Array.isArray, f = (e) => x(e) === "[object Map]", p = (e) => x(e) === "[object Set]", m = (e) => x(e) === "[object Date]", h = (e) => typeof e == "function", g = (e) => typeof e == "string", _ = (e) => typeof e == "symbol", v = (e) => typeof e == "object" && !!e, y = (e) => (v(e) || h(e)) && h(e.then) && h(e.catch), b = Object.prototype.toString, x = (e) => b.call(e), ee = (e) => x(e).slice(8, -1), S = (e) => x(e) === "[object Object]", C = (e) => g(e) && e !== "NaN" && e[0] !== "-" && "" + parseInt(e, 10) === e, w = /* @__PURE__ */ e(",key,ref,ref_for,ref_key,onVnodeBeforeMount,onVnodeMounted,onVnodeBeforeUpdate,onVnodeUpdated,onVnodeBeforeUnmount,onVnodeUnmounted"), te = 1e4, t = (e) => {
	let t = /* @__PURE__ */ Object.create(null), n = 0;
	return ((r) => {
		let i = t[r];
		return i === void 0 ? (++n > te && (t = /* @__PURE__ */ Object.create(null), n = 1), t[r] = e(r)) : i;
	});
}, ne = /-\w/g, E = /* @__PURE__ */ t((e) => e.replace(ne, (e) => e.slice(1).toUpperCase())), re = /\B([A-Z])/g, D = /* @__PURE__ */ t((e) => e.replace(re, "-$1").toLowerCase()), O = /* @__PURE__ */ t((e) => e.charAt(0).toUpperCase() + e.slice(1)), ie = /* @__PURE__ */ t((e) => e ? `on${O(e)}` : ""), k = (e, t) => !Object.is(e, t), ae = (e, ...t) => {
	for (let n = 0; n < e.length; n++) e[n](...t);
}, A = (e, t, n, r = !1) => {
	Object.defineProperty(e, t, {
		configurable: !0,
		enumerable: !1,
		writable: r,
		value: n
	});
}, oe = (e) => {
	let t = parseFloat(e);
	return isNaN(t) ? e : t;
}, n = (e) => {
	let t = g(e) ? Number(e) : NaN;
	return isNaN(t) ? e : t;
}, ce, le = () => ce ||= typeof globalThis < "u" ? globalThis : typeof self < "u" ? self : typeof window < "u" ? window : typeof global < "u" ? global : {};
function j(e) {
	if (d(e)) {
		let t = {};
		for (let n = 0; n < e.length; n++) {
			let r = e[n];
			if (!r) continue;
			let i = g(r) ? de(r) : j(r);
			if (i) for (let e in i) t[e] = i[e];
		}
		return t;
	}
	if (g(e) || v(e)) return e;
}
var M = /;(?![^(]*\))/g, ue = /"(?:[^"\\]|\\[^])*"|'(?:[^'\\]|\\[^])*'|\\[^]|\/\*[^]*?\*\//g;
function de(e) {
	var t;
	let n = {}, r = (t = e.includes("/*") ? e.replace(ue, (e) => e.startsWith("/*") ? "" : e) : e).includes(")") ? t.split(M) : t.split(";");
	for (let e = 0; e < r.length; e++) {
		let t = r[e], i = t.indexOf(":");
		if (i === -1 || i === t.length - 1) continue;
		let a = t.slice(0, i).trim();
		n[a] = t.slice(i + 1).trim();
	}
	return n;
}
function N(e) {
	let t = "";
	if (g(e)) return e.trim();
	if (d(e)) for (let n = 0; n < e.length; n++) {
		let r = N(e[n]);
		r && (t = t ? t + " " + r : r);
	}
	else if (v(e)) {
		for (let n in e) e[n] && (t = t ? t + " " + n : n);
		return t.trim();
	}
	return t;
}
var r = "itemscope,allowfullscreen,disablepictureinpicture,disableremoteplayback,formnovalidate,ismap,nomodule,novalidate,playsinline,readonly", pe = /* @__PURE__ */ e(r);
r + "";
function me(e) {
	return !!e || e === "";
}
function he(e, t, n) {
	if (e.length !== t.length) return !1;
	let r = !0;
	for (let i = 0; r && i < e.length; i++) r = et(e[i], t[i], n);
	return r;
}
function ge(e, t, n) {
	let r = f(e), i = f(t);
	if (r || i || (r = p(e), i = p(t), r || i)) return r && i ? function(e, t, n) {
		if (e.size !== t.size) return !1;
		let r = Array.from(t), i = new Uint8Array(r.length);
		for (let t of e) {
			let e = -1;
			for (let a = 0; a < r.length; a++) if (!i[a] && et(t, r[a], n)) {
				e = a;
				break;
			}
			if (e < 0) return !1;
			i[e] = 1;
		}
		return !0;
	}(e, t, n) : !1;
	if (Object.keys(e).length !== Object.keys(t).length) return !1;
	for (let r in e) {
		let i = u(e, r), a = u(t, r);
		if (i && !a || !i && a || !et(e[r], t[r], n)) return !1;
	}
	return nt(e) === nt(t);
}
function _e(e, t, n, r) {
	n ||= [/* @__PURE__ */ new Map(), /* @__PURE__ */ new Map()];
	let [i, a] = n;
	if (i.has(e) || a.has(t)) return i.get(e) === t && a.get(t) === e;
	i.set(e, t), a.set(t, e);
	let o = r(e, t, n);
	return i.delete(e), a.delete(t), o;
}
function et(e, t, n) {
	if (e === t) return !0;
	let r = m(e), i = m(t);
	return r || i ? r && i ? e.getTime() === t.getTime() : !1 : (r = _(e), i = _(t), r || i ? e === t : (r = d(e), i = d(t), r || i ? r && i ? _e(e, t, n, he) : !1 : (r = v(e), i = v(t), r || i ? !r || !i ? !1 : _e(e, t, n, ge) : String(e) === String(t))));
}
function tt(e, t) {
	return e.findIndex((e) => et(e, t));
}
function nt(e) {
	return Object.getPrototypeOf(e) === null && e[Symbol.toPrimitive] == null && typeof e.toString != "function" && typeof e.valueOf != "function" ? x(e) : String(e);
}
var rt = (e) => !!(e && e.__v_isRef === !0), it = (e) => g(e) ? e : e == null ? "" : d(e) || v(e) && (e.toString === b || !h(e.toString)) ? rt(e) ? it(e.value) : JSON.stringify(e, at, 2) : String(e), at = (e, t) => rt(t) ? at(e, t.value) : f(t) ? { [`Map(${t.size})`]: [...t.entries()].reduce((e, [t, n], r) => (e[ot(t, r) + " =>"] = n, e), {}) } : p(t) ? { [`Set(${t.size})`]: [...t.values()].map((e) => ot(e)) } : _(t) ? ot(t) : v(t) && !d(t) && !S(t) ? String(t) : t, ot = (e, t = "") => _(e) ? `Symbol(${e.description ?? t})` : e, 
// node_modules/@vue/reactivity/dist/reactivity.esm-bundler.js
P, st = class {
	constructor(e = !1) {
		this.detached = e, this._active = !0, this._on = 0, this.effects = [], this.cleanups = [], this._isPaused = !1, this._warnOnRun = !0, this.__v_skip = !0, !e && P && (P.active ? (this.parent = P, this.index = (P.scopes || (P.scopes = [])).push(this) - 1) : (this._active = !1, this._warnOnRun = !1));
	}
	get active() {
		return this._active;
	}
	pause() {
		if (this._active) {
			this._isPaused = !0;
			let e, t;
			if (this.scopes) {
				let n = this.scopes.slice();
				for (e = 0, t = n.length; e < t; e++) n[e].pause();
			}
			for (e = 0, t = this.effects.length; e < t; e++) this.effects[e].pause();
		}
	}
	resume() {
		if (this._active && this._isPaused) {
			this._isPaused = !1;
			let e, t;
			if (this.scopes) {
				let n = this.scopes.slice();
				for (e = 0, t = n.length; e < t; e++) n[e].resume();
			}
			let n = this.effects.slice();
			for (e = 0, t = n.length; e < t; e++) n[e].resume();
		}
	}
	run(e) {
		if (this._active) {
			let t = P;
			try {
				return P = this, e();
			} finally {
				P = t;
			}
		}
	}
	on() {
		++this._on === 1 && (this.prevScope = P, P = this);
	}
	off() {
		if (this._on > 0 && --this._on === 0) {
			if (P === this) P = this.prevScope;
			else {
				let e = P;
				for (; e;) {
					if (e.prevScope === this) {
						e.prevScope = this.prevScope;
						break;
					}
					e = e.prevScope;
				}
			}
			this.prevScope = void 0;
		}
	}
	stop(e) {
		if (this._active) {
			this._active = !1;
			let t, n;
			for (t = 0, n = this.effects.length; t < n; t++) this.effects[t].stop();
			for (this.effects.length = 0, t = 0, n = this.cleanups.length; t < n; t++) this.cleanups[t]();
			if (this.cleanups.length = 0, this.scopes) {
				let e = this.scopes.slice();
				for (t = 0, n = e.length; t < n; t++) e[t].stop(!0);
				this.scopes.length = 0;
			}
			if (!this.detached && this.parent && !e) {
				let e = this.parent.scopes.pop();
				e && e !== this && (this.parent.scopes[this.index] = e, e.index = this.index);
			}
			this.parent = void 0;
		}
	}
};
function ct() {
	return P;
}
function lt(e, t = !1) {
	P && (P.active ? P.cleanups.push(e) : e());
}
var F, ut = /* @__PURE__ */ new WeakSet(), dt = class {
	constructor(e) {
		this.fn = e, this.deps = void 0, this.depsTail = void 0, this.flags = 5, this.next = void 0, this.cleanup = void 0, this.scheduler = void 0, P && (P.active ? P.effects.push(this) : this.flags &= -2);
	}
	pause() {
		this.flags |= 64;
	}
	resume() {
		this.flags & 64 && (this.flags &= -65, this.flags & 1 && ut.has(this) && (ut.delete(this), this.trigger()));
	}
	notify() {
		this.flags & 2 && !(this.flags & 32) || this.flags & 8 || ht(this);
	}
	run() {
		if (!(this.flags & 1)) return this.fn();
		this.flags |= 2;
		try {
			fn(this), en(this);
			let e = F, t = cn;
			F = this, cn = !0;
			try {
				return this.fn();
			} finally {
				tn(this), F = e, cn = t;
			}
		} finally {
			this.flags &= -3, this.flags & 1 || nn(this);
		}
	}
	stop() {
		this.flags &= -2, this.flags & 2 || nn(this), fn(this), this.onStop &&= (this.onStop(), void 0);
	}
	trigger() {
		this.flags & 64 ? ut.add(this) : this.scheduler ? this.scheduler() : this.runIfDirty();
	}
	runIfDirty() {
		rn(this) && this.run();
	}
	get dirty() {
		return rn(this);
	}
}, ft = 0, pt, mt;
function ht(e, t = !1) {
	e.flags |= 8, t ? (e.next = mt, mt = e) : (e.next = pt, pt = e);
}
function gt() {
	ft++;
}
function _t() {
	if (--ft > 0) return;
	if (mt) {
		let e = mt;
		for (mt = void 0; e;) {
			let t = e.next;
			e.next = void 0, e.flags &= -9, e = t;
		}
	}
	let e;
	for (; pt;) {
		let t = pt;
		for (pt = void 0; t;) {
			let n = t.next;
			if (t.next = void 0, t.flags &= -9, t.flags & 1) try {
				t.trigger();
			} catch (t) {
				e ||= t;
			}
			t = n;
		}
	}
	if (e) throw e;
}
function en(e) {
	for (let t = e.deps; t; t = t.nextDep) t.version = -1, t.prevActiveLink = t.dep.activeLink, t.dep.activeLink = t;
}
function tn(e) {
	let t, n = e.depsTail, r = n;
	for (; r;) {
		let e = r.prevDep;
		r.version === -1 ? (r === n && (n = e), on(r), sn(r)) : t = r, r.dep.activeLink = r.prevActiveLink, r.prevActiveLink = void 0, r = e;
	}
	e.deps = t, e.depsTail = n;
}
function nn(e) {
	for (let t = e.deps; t; t = t.nextDep) on(t);
	e.deps = e.depsTail = void 0;
}
function rn(e) {
	for (let t = e.deps; t; t = t.nextDep) if (t.dep.version !== t.version || t.dep.computed && (an(t.dep.computed) || t.dep.version !== t.version)) return !0;
	return !!e._dirty;
}
function an(e) {
	if (e.flags & 4 && !(e.flags & 16) || (e.flags &= -17, e.globalVersion === pn) || (e.globalVersion = pn, !e.isSSR && e.flags & 128 && (!e.deps && !e._dirty || !rn(e)))) return;
	e.flags |= 2;
	let t = e.dep, n = F, r = cn;
	F = e, cn = !0;
	try {
		en(e);
		let n = e.fn(e._value);
		(t.version === 0 || k(n, e._value)) && (e.flags |= 128, e._value = n, t.version++);
	} catch (e) {
		throw t.version++, e;
	} finally {
		F = n, cn = r, tn(e), e.flags &= -3;
	}
}
function on(e, t = !1) {
	let { dep: n, prevSub: r, nextSub: i } = e;
	if (r && (r.nextSub = i, e.prevSub = void 0), i && (i.prevSub = r, e.nextSub = void 0), n.subs === e && (n.subs = r, !r && n.computed)) {
		n.computed.flags &= -5;
		for (let e = n.computed.deps; e; e = e.nextDep) on(e, !0);
	}
	!t && !--n.sc && n.map && n.map.delete(n.key);
}
function sn(e) {
	let { prevDep: t, nextDep: n } = e;
	t && (t.nextDep = n, e.prevDep = void 0), n && (n.prevDep = t, e.nextDep = void 0);
}
var cn = !0, ln = [];
function un() {
	ln.push(cn), cn = !1;
}
function dn() {
	let e = ln.pop();
	cn = e === void 0 || e;
}
function fn(e) {
	let { cleanup: t } = e;
	if (e.cleanup = void 0, t) {
		let e = F;
		F = void 0;
		try {
			t();
		} finally {
			F = e;
		}
	}
}
var pn = 0, mn = class {
	constructor(e, t) {
		this.sub = e, this.dep = t, this.version = t.version, this.nextDep = this.prevDep = this.nextSub = this.prevSub = this.prevActiveLink = void 0;
	}
}, hn = class {
	constructor(e) {
		this.computed = e, this.version = 0, this.activeLink = void 0, this.subs = void 0, this.map = void 0, this.key = void 0, this.sc = 0, this.__v_skip = !0;
	}
	track(e) {
		if (!F || !cn || F === this.computed) return;
		let t = this.activeLink;
		if (t === void 0 || t.sub !== F) t = this.activeLink = new mn(F, this), F.deps ? (t.prevDep = F.depsTail, F.depsTail.nextDep = t, F.depsTail = t) : F.deps = F.depsTail = t, gn(t);
		else if (t.version === -1 && (t.version = this.version, t.nextDep)) {
			let e = t.nextDep;
			e.prevDep = t.prevDep, t.prevDep && (t.prevDep.nextDep = e), t.prevDep = F.depsTail, t.nextDep = void 0, F.depsTail.nextDep = t, F.depsTail = t, F.deps === t && (F.deps = e);
		}
		return t;
	}
	trigger(e) {
		this.version++, pn++, this.notify(e);
	}
	notify(e) {
		gt();
		try {
			for (let e = this.subs; e; e = e.prevSub) e.sub.notify() && e.sub.dep.notify();
		} finally {
			_t();
		}
	}
};
function gn(e) {
	if (e.dep.sc++, e.sub.flags & 4) {
		let t = e.dep.computed;
		if (t && !e.dep.subs) {
			t.flags |= 20;
			for (let e = t.deps; e; e = e.nextDep) gn(e);
		}
		let n = e.dep.subs;
		n !== e && (e.prevSub = n, n && (n.nextSub = e)), e.dep.subs = e;
	}
}
var _n = /* @__PURE__ */ new WeakMap(), er = /* @__PURE__ */ Symbol(""), tr = /* @__PURE__ */ Symbol(""), nr = /* @__PURE__ */ Symbol("");
function I(e, t, n) {
	if (cn && F) {
		let t = _n.get(e);
		t || _n.set(e, t = /* @__PURE__ */ new Map());
		let r = t.get(n);
		r || (t.set(n, r = new hn()), r.map = t, r.key = n), r.track();
	}
}
function rr(e, t, n, r, i, a) {
	let o = _n.get(e);
	if (!o) {
		pn++;
		return;
	}
	let s = (e) => {
		e && e.trigger();
	};
	if (gt(), t === "clear") o.forEach(s);
	else {
		let i = d(e), a = i && C(n);
		if (i && n === "length") {
			let e = Number(r);
			o.forEach((t, n) => {
				(n === "length" || n === nr || !_(n) && n >= e) && s(t);
			});
		} else switch ((n !== void 0 || o.has(void 0)) && s(o.get(n)), a && s(o.get(nr)), t) {
			case "add":
				if (i) a && s(o.get("length"));
				else {
					s(o.get(er));
					let t = o.get(tr);
					t && f(e) && s(t);
				}
				break;
			case "delete":
				if (!i) {
					s(o.get(er));
					let t = o.get(tr);
					t && f(e) && s(t);
				}
				break;
			case "set": if (!i) {
				let t = o.get(er);
				t && f(e) && s(t);
			}
		}
	}
	_t();
}
function ir(e) {
	let t = /* @__PURE__ */ R(e);
	return t === e || (I(t, "iterate", nr), /* @__PURE__ */ L(e)) ? t : /* @__PURE__ */ ia(e) ? /* @__PURE__ */ ra(e) ? t.map((e) => oa(z(e))) : t.map(oa) : t.map(z);
}
function ar(e) {
	return I(e = /* @__PURE__ */ R(e), "iterate", nr), e;
}
var or = (e) => oa(z(e));
function sr(e) {
	return /* @__PURE__ */ ia(e) ? /* @__PURE__ */ ra(e) ? or : oa : z;
}
var cr = {
	__proto__: null,
	[Symbol.iterator]() {
		return lr(this, Symbol.iterator, sr(this));
	},
	concat(...e) {
		return ir(this).concat(...e.map((e) => d(e) ? ir(e) : e));
	},
	entries() {
		let e = sr(this);
		return lr(this, "entries", (t) => (t[1] = e(t[1]), t));
	},
	every(e, t) {
		return fr(this, "every", e, t, void 0, arguments);
	},
	filter(e, t) {
		return fr(this, "filter", e, t, (e) => e.map(sr(this)), arguments);
	},
	find(e, t) {
		return fr(this, "find", e, t, (e) => sr(this)(e), arguments);
	},
	findIndex(e, t) {
		return fr(this, "findIndex", e, t, void 0, arguments);
	},
	findLast(e, t) {
		return fr(this, "findLast", e, t, (e) => sr(this)(e), arguments);
	},
	findLastIndex(e, t) {
		return fr(this, "findLastIndex", e, t, void 0, arguments);
	},
	forEach(e, t) {
		return fr(this, "forEach", e, t, void 0, arguments);
	},
	includes(...e) {
		return mr(this, "includes", e);
	},
	indexOf(...e) {
		return mr(this, "indexOf", e);
	},
	join(e) {
		return ir(this).join(e);
	},
	lastIndexOf(...e) {
		return mr(this, "lastIndexOf", e);
	},
	map(e, t) {
		return fr(this, "map", e, t, void 0, arguments);
	},
	pop() {
		return hr(this, "pop");
	},
	push(...e) {
		return hr(this, "push", e);
	},
	reduce(e, ...t) {
		return pr(this, "reduce", e, t);
	},
	reduceRight(e, ...t) {
		return pr(this, "reduceRight", e, t);
	},
	shift() {
		return hr(this, "shift");
	},
	some(e, t) {
		return fr(this, "some", e, t, void 0, arguments);
	},
	splice(...e) {
		return hr(this, "splice", e);
	},
	toReversed() {
		return ir(this).toReversed();
	},
	toSorted(e) {
		return ir(this).toSorted(e);
	},
	toSpliced(...e) {
		return ir(this).toSpliced(...e);
	},
	unshift(...e) {
		return hr(this, "unshift", e);
	},
	values() {
		return lr(this, "values", sr(this));
	}
};
function lr(e, t, n) {
	let r = ar(e), i = r[t], a = i.call(r);
	if (r !== e && !/* @__PURE__ */ L(e)) {
		if (a[Symbol.toStringTag] === "Array Iterator") {
			let e = Object.create(Object.getPrototypeOf(a));
			return e.next = () => ur(a.next(), n), i !== dr[t] && Object.defineProperties(e, {
				return: { get() {
					let e = a.return;
					return typeof e == "function" ? e.bind(a) : e;
				} },
				throw: { get() {
					let e = a.throw;
					return typeof e == "function" ? e.bind(a) : e;
				} }
			}), e;
		}
		a._next = a.next, a.next = (...e) => ur(Reflect.apply(a._next, a, e), n);
	}
	return a;
}
function ur(e, t) {
	return e.done || (e.value = t(e.value)), e;
}
var dr = Array.prototype;
function fr(e, t, n, r, i, a) {
	let o = ar(e), s = o !== e && !/* @__PURE__ */ L(e), c = o[t];
	if (c !== dr[t]) {
		let t = c.apply(e, a);
		return s ? z(t) : t;
	}
	let l = n;
	if (o !== e) {
		if (s) {
			let t = sr(e);
			l = function(r, i) {
				return n.call(this, t(r), i, e);
			};
		} else n.length > 2 && (l = function(t, r) {
			return n.call(this, t, r, e);
		});
	}
	let u = c.call(o, l, r);
	return s && i ? i(u) : u;
}
function pr(e, t, n, r) {
	let i = ar(e), a = i !== e && !/* @__PURE__ */ L(e), o = n, s = !1;
	if (i !== e) {
		if (a) {
			let t = sr(e);
			s = r.length === 0, o = function(r, i, a) {
				return s && (s = !1, r = t(r)), n.call(this, r, t(i), a, e);
			};
		} else n.length > 3 && (o = function(t, r, i) {
			return n.call(this, t, r, i, e);
		});
	}
	let c = i[t](o, ...r);
	return s ? sr(e)(c) : c;
}
function mr(e, t, n) {
	let r = /* @__PURE__ */ R(e);
	I(r, "iterate", nr);
	let i = r[t](...n);
	return (i === -1 || i === !1) && /* @__PURE__ */ aa(n[0]) ? (n[0] = /* @__PURE__ */ R(n[0]), r[t](...n)) : i;
}
function hr(e, t, n = []) {
	un(), gt();
	let r = (/* @__PURE__ */ R(e))[t].apply(e, n);
	return _t(), dn(), r;
}
var gr = /* @__PURE__ */ new Set(/* @__PURE__ */ Object.getOwnPropertyNames(Symbol).filter((e) => e !== "arguments" && e !== "caller").map((e) => Symbol[e]).filter(_));
function _r(e) {
	_(e) || (e = String(e));
	let t = /* @__PURE__ */ R(this);
	return I(t, "has", e), u(t, e);
}
var ei = class {
	constructor(e = !1, t = !1, n = !1) {
		this._isReadonly = e, this._isShallow = t, this._isRef = n;
	}
	get(e, t, n) {
		if (t === "__v_skip") return e.__v_skip;
		let r = this._isReadonly, i = this._isShallow;
		if (t === "__v_isReactive") return !r;
		if (t === "__v_isReadonly") return r;
		if (t === "__v_isShallow") return i;
		if (t === "__v_raw") return n === (r ? i ? _i : gi : i ? hi : mi).get(e) || Object.getPrototypeOf(e) === Object.getPrototypeOf(n) ? e : void 0;
		let a = d(e);
		if (!r) {
			let e;
			if (a && (e = cr[t])) return e;
			if (t === "hasOwnProperty") return _r;
		}
		let o = Reflect.get(e, t, this._isRef ? e : n);
		if ((_(t) ? gr.has(t) : t === "__proto__" || t === "__v_isRef" || t === "__isVue") || (r || I(e, "get", t), i)) return o;
		if (v(o)) {
			if (/* @__PURE__ */ B(o)) {
				let e = a && C(t) ? o : o.value;
				return r && v(e) ? /* @__PURE__ */ ta(e) : e;
			}
			return r ? /* @__PURE__ */ ta(o) : /* @__PURE__ */ ea(o);
		}
		return o;
	}
}, ti = class extends ei {
	constructor(e = !1, t = !1) {
		super(!1, e, t);
	}
	set(e, t, n, r) {
		let i = e[t], a = d(e) && C(t);
		if (!this._isShallow) {
			let e = /* @__PURE__ */ ia(i);
			if (!/* @__PURE__ */ L(n) && !/* @__PURE__ */ ia(n) && (i = /* @__PURE__ */ R(i), n = /* @__PURE__ */ R(n)), !a && /* @__PURE__ */ B(i) && !/* @__PURE__ */ B(n)) return e || (i.value = n), !0;
		}
		let o = a ? Number(t) < e.length : u(e, t), s = Reflect.set(e, t, n, this._isRef ? e : r);
		return s && (r === (this._isShallow ? hi : mi).get(e) || e === /* @__PURE__ */ R(r)) && (o ? k(n, i) && rr(e, "set", t, n, i) : rr(e, "add", t, n)), s;
	}
	deleteProperty(e, t) {
		let n = u(e, t), r = e[t], i = Reflect.deleteProperty(e, t);
		return i && n && rr(e, "delete", t, void 0, r), i;
	}
	has(e, t) {
		let n = Reflect.has(e, t);
		return _(t) && gr.has(t) || I(e, "has", t), n;
	}
	ownKeys(e) {
		return I(e, "iterate", d(e) ? "length" : er), Reflect.ownKeys(e);
	}
}, ni = class extends ei {
	constructor(e = !1, t = !1) {
		super(!0, e, t);
	}
	set(e, t) {
		return !0;
	}
	deleteProperty(e, t) {
		return !0;
	}
}, ri = /* @__PURE__ */ new ti(), ii = /* @__PURE__ */ new ni(), ai = /* @__PURE__ */ new ti(!0), oi, si = (e) => e, ci = (e) => Reflect.getPrototypeOf(e);
function li(e) {
	return function(...t) {
		return e === "delete" ? !1 : e === "clear" ? void 0 : this;
	};
}
function ui(e, t) {
	let n = function(e, t) {
		let n = {
			get(n) {
				let r = this.__v_raw, i = /* @__PURE__ */ R(r), a = /* @__PURE__ */ R(n);
				e || (k(n, a) && I(i, "get", n), I(i, "get", a));
				let { has: o } = ci(i), s = t ? si : e ? oa : z;
				if (o.call(i, n)) return s(r.get(n));
				if (o.call(i, a)) return s(r.get(a));
				r !== i && r.get(n);
			},
			get size() {
				let t = this.__v_raw;
				return !e && I(/* @__PURE__ */ R(t), "iterate", er), t.size;
			},
			has(t) {
				let n = this.__v_raw, r = /* @__PURE__ */ R(n), i = /* @__PURE__ */ R(t);
				return e || (k(t, i) && I(r, "has", t), I(r, "has", i)), t === i ? n.has(t) : n.has(t) || n.has(i);
			},
			forEach(n, r) {
				let i = this, a = i.__v_raw, o = /* @__PURE__ */ R(a), s = t ? si : e ? oa : z;
				return !e && I(o, "iterate", er), a.forEach((e, t) => n.call(r, s(e), s(t), i));
			}
		};
		return s(n, e ? {
			add: li("add"),
			set: li("set"),
			delete: li("delete"),
			clear: li("clear")
		} : {
			add(e) {
				let n = /* @__PURE__ */ R(this), r = ci(n), i = /* @__PURE__ */ R(e), a = !t && !/* @__PURE__ */ L(e) && !/* @__PURE__ */ ia(e) ? i : e;
				return r.has.call(n, a) || k(e, a) && r.has.call(n, e) || k(i, a) && r.has.call(n, i) || (n.add(a), rr(n, "add", a, a)), this;
			},
			set(e, n) {
				t || /* @__PURE__ */ L(n) || /* @__PURE__ */ ia(n) || (n = /* @__PURE__ */ R(n));
				let r = /* @__PURE__ */ R(this), { has: i, get: a } = ci(r), o = i.call(r, e);
				o ||= (e = /* @__PURE__ */ R(e), i.call(r, e));
				let s = a.call(r, e);
				return r.set(e, n), o ? k(n, s) && rr(r, "set", e, n, s) : rr(r, "add", e, n), this;
			},
			delete(e) {
				let t = /* @__PURE__ */ R(this), { has: n, get: r } = ci(t), i = n.call(t, e);
				i ||= (e = /* @__PURE__ */ R(e), n.call(t, e));
				let a = r ? r.call(t, e) : void 0, o = t.delete(e);
				return i && rr(t, "delete", e, void 0, a), o;
			},
			clear() {
				let e = /* @__PURE__ */ R(this), t = e.size !== 0, n = e.clear();
				return t && rr(e, "clear", void 0, void 0, void 0), n;
			}
		}), [
			"keys",
			"values",
			"entries",
			Symbol.iterator
		].forEach((r) => {
			n[r] = function(e, t, n) {
				return function(...r) {
					let i = this.__v_raw, a = /* @__PURE__ */ R(i), o = f(a), c = e === "entries" || e === Symbol.iterator && o, l = e === "keys" && o, u = i[e](...r), d = n ? si : t ? oa : z;
					return !t && I(a, "iterate", l ? tr : er), s(Object.create(u), { next() {
						let { value: e, done: t } = u.next();
						return t ? {
							value: e,
							done: t
						} : {
							value: c ? [d(e[0]), d(e[1])] : d(e),
							done: t
						};
					} });
				};
			}(r, e, t);
		}), n;
	}(e, t);
	return (r, i, a) => i === "__v_isReactive" ? !e : i === "__v_isReadonly" ? e : i === "__v_isShallow" ? t : i === "__v_raw" ? r : Reflect.get(u(n, i) && i in r ? n : r, i, a);
}
var di = { get: /* @__PURE__ */ ui(!1, !1) }, fi = { get: /* @__PURE__ */ ui(!1, !0) }, pi = { get: /* @__PURE__ */ ui(!0, !1) }, mi = /* @__PURE__ */ new WeakMap(), hi = /* @__PURE__ */ new WeakMap(), gi = /* @__PURE__ */ new WeakMap(), _i = /* @__PURE__ */ new WeakMap();
// @__NO_SIDE_EFFECTS__
function ea(e) {
	return na(e, !1, ri, di, mi);
}
// @__NO_SIDE_EFFECTS__
function ta(e) {
	return na(e, !0, ii, pi, gi);
}
function na(e, t, n, r, i) {
	if (!v(e) || e.__v_raw && !(t && e.__v_isReactive) || e.__v_skip || !Object.isExtensible(e)) return e;
	let a = i.get(e);
	if (a) return a;
	if (i === mi && e.__v_isReadonly) return e;
	let o = function(e) {
		switch (e) {
			case "Object":
			case "Array": return 1;
			case "Map":
			case "Set":
			case "WeakMap":
			case "WeakSet": return 2;
			default: return 0;
		}
	}(ee(e));
	if (o === 0) return e;
	let s = new Proxy(e, o === 2 ? r : e.__v_isRef === !0 ? function(e, t) {
		oi ||= [];
		let n = (e ? 2 : 0) | !!t;
		return oi[n] || (oi[n] = e ? new ni(t, !0) : new ti(t, !0));
	}(t, n._isShallow) : n);
	return i.set(e, s), s;
}
// @__NO_SIDE_EFFECTS__
function ra(e) {
	return /* @__PURE__ */ ia(e) ? /* @__PURE__ */ ra(e.__v_raw) : v(e) && !!e.__v_isReactive;
}
// @__NO_SIDE_EFFECTS__
function ia(e) {
	return v(e) && !!e.__v_isReadonly;
}
// @__NO_SIDE_EFFECTS__
function L(e) {
	return v(e) && !!e.__v_isShallow;
}
// @__NO_SIDE_EFFECTS__
function aa(e) {
	return v(e) && !!e.__v_raw;
}
// @__NO_SIDE_EFFECTS__
function R(e) {
	let t = v(e) && e.__v_raw;
	return t ? /* @__PURE__ */ R(t) : e;
}
var z = (e) => v(e) ? /* @__PURE__ */ ea(e) : e, oa = (e) => v(e) ? /* @__PURE__ */ ta(e) : e;
// @__NO_SIDE_EFFECTS__
function B(e) {
	return v(e) && e.__v_isRef === !0;
}
// @__NO_SIDE_EFFECTS__
function sa(e) {
	return la(e, !1);
}
// @__NO_SIDE_EFFECTS__
function ca(e) {
	return la(e, !0);
}
function la(e, t) {
	return /* @__PURE__ */ B(e) ? e : new ua(e, t);
}
var ua = class {
	constructor(e, t) {
		if (this.dep = new hn(), this.__v_isRef = !0, this.__v_isShallow = !1, t || !v(e)) this._rawValue = this._value = e;
		else {
			let t = /* @__PURE__ */ R(e);
			t === e ? (this._value = z(e), this._rawValue = e) : (this._value = e, this._rawValue = /* @__PURE__ */ L(e) || /* @__PURE__ */ ia(e) ? e : t);
		}
		this.__v_isShallow = t;
	}
	get value() {
		return this.dep.track(), this._value;
	}
	set value(e) {
		let t = this._rawValue, n = this.__v_isShallow || !v(e) || /* @__PURE__ */ L(e) || /* @__PURE__ */ ia(e);
		e = n ? e : /* @__PURE__ */ R(e), k(e, t) && (this._rawValue = e, this._value = n ? e : z(e), this.dep.trigger());
	}
};
function da(e) {
	e.dep && e.dep.trigger();
}
function fa(e) {
	return /* @__PURE__ */ B(e) ? e.value : e;
}
function pa(e) {
	return h(e) ? e() : fa(e);
}
var ma = {
	get: (e, t, n) => t === "__v_raw" ? e : fa(Reflect.get(e, t, n)),
	set: (e, t, n, r) => {
		let i = e[t];
		return /* @__PURE__ */ B(i) && !/* @__PURE__ */ B(n) ? (i.value = n, !0) : Reflect.set(e, t, n, r);
	}
};
function ha(e) {
	return /* @__PURE__ */ ra(e) ? e : new Proxy(e, ma);
}
var ga = class {
	constructor(e) {
		this.__v_isRef = !0, this._value = void 0;
		let t = this.dep = new hn(), { get: n, set: r } = e(t.track.bind(t), t.trigger.bind(t));
		this._get = n, this._set = r;
	}
	get value() {
		return this._value = this._get();
	}
	set value(e) {
		this._set(e);
	}
};
// @__NO_SIDE_EFFECTS__
function _a(e) {
	let t = d(e) ? Array(e.length) : {};
	for (let n in e) t[n] = ro(e, n);
	return t;
}
var eo = class {
	constructor(e, t, n) {
		this._object = e, this._defaultValue = n, this.__v_isRef = !0, this._value = void 0, this._key = _(t) ? t : String(t), this._raw = /* @__PURE__ */ R(e);
		let r = !0, i = e;
		if (!d(e) || _(this._key) || !C(this._key)) do
			r = !/* @__PURE__ */ aa(i) || /* @__PURE__ */ L(i);
		while (r && (i = i.__v_raw));
		this._shallow = r;
	}
	get value() {
		let e = this._object[this._key];
		return this._shallow && (e = fa(e)), this._value = e === void 0 ? this._defaultValue : e;
	}
	set value(e) {
		if (this._shallow && /* @__PURE__ */ B(this._raw[this._key])) {
			let t = this._object[this._key];
			if (/* @__PURE__ */ B(t)) {
				t.value = e;
				return;
			}
		}
		this._object[this._key] = e;
	}
	get dep() {
		return function(e, t) {
			let n = _n.get(e);
			return n && n.get(t);
		}(this._raw, this._key);
	}
}, to = class {
	constructor(e) {
		this._getter = e, this.__v_isRef = !0, this.__v_isReadonly = !0, this._value = void 0;
	}
	get value() {
		return this._value = this._getter();
	}
};
// @__NO_SIDE_EFFECTS__
function no(e, t, n) {
	return /* @__PURE__ */ B(e) ? e : h(e) ? new to(e) : v(e) && arguments.length > 1 ? ro(e, t, n) : /* @__PURE__ */ sa(e);
}
function ro(e, t, n) {
	return new eo(e, t, n);
}
var io = class {
	constructor(e, t, n) {
		this.fn = e, this.setter = t, this._value = void 0, this.dep = new hn(this), this.__v_isRef = !0, this.deps = void 0, this.depsTail = void 0, this.flags = 16, this.globalVersion = pn - 1, this.next = void 0, this.effect = this, this.__v_isReadonly = !t, this.isSSR = n;
	}
	notify() {
		if (this.flags |= 16, !(this.flags & 8) && F !== this) return ht(this, !0), !0;
	}
	get value() {
		let e = this.dep.track();
		return an(this), e && (e.version = this.dep.version), this._value;
	}
	set value(e) {
		this.setter && this.setter(e);
	}
};
// @__NO_SIDE_EFFECTS__
function ao(e, t, n = !1) {
	let r, i;
	return h(e) ? r = e : (r = e.get, i = e.set), new io(r, i, n);
}
var oo = {}, so = /* @__PURE__ */ new WeakMap(), co = void 0;
function lo(e, t = !1, n = co) {
	if (n) {
		let t = so.get(n);
		t || so.set(n, t = []), t.push(e);
	}
}
function uo(e, t, n = T) {
	let { immediate: r, deep: i, once: a, scheduler: o, augmentJob: s, call: l, onStop: u } = n, f = (e) => i ? e : /* @__PURE__ */ L(e) || i === !1 || i === 0 ? fo(e, 1) : fo(e), p, m, g, _, v = !1, y = !1;
	if (/* @__PURE__ */ B(e) ? (m = () => e.value, v = /* @__PURE__ */ L(e)) : /* @__PURE__ */ ra(e) ? (m = () => f(e), v = !0) : d(e) ? (y = !0, v = e.some((e) => /* @__PURE__ */ ra(e) || /* @__PURE__ */ L(e)), m = () => e.map((e) => {
		if (/* @__PURE__ */ B(e)) return e.value;
		if (/* @__PURE__ */ ra(e)) return f(e);
		if (h(e)) return l ? l(e, 2) : e();
	})) : m = h(e) ? t ? l ? () => l(e, 2) : e : () => {
		g && g();
		let t = co;
		co = p;
		try {
			return l ? l(e, 3, [_]) : e(_);
		} finally {
			co = t;
		}
	} : fe, t && i) {
		let e = m, t = i === !0 ? 1e400 : i;
		m = () => fo(e(), y ? t + 1 : t);
	}
	let b = ct(), x = () => {
		p.stop(), b && b.active && c(b.effects, p);
	}, ee = !1;
	if (a && t) {
		let e = t;
		t = (...t) => {
			ee = !0;
			try {
				return e(...t);
			} finally {
				x();
			}
		};
	}
	let S = y ? Array(e.length).fill(oo) : oo, C = (e) => {
		if (!ee && p.flags & 1 && (p.dirty || e)) {
			if (t) {
				let n = p.run();
				if (e || i || v || (y ? n.some((e, t) => k(e, S[t])) : k(n, S))) {
					let e = co;
					un();
					try {
						g && g(), co = p;
						let e = [
							n,
							S === oo ? void 0 : y && S[0] === oo ? [] : S,
							_
						];
						S = n, l ? l(t, 3, e) : t(...e);
					} finally {
						co = e, dn();
					}
				}
			} else p.run();
		}
	};
	return s && s(C), p = new dt(m), p.scheduler = o ? () => o(C, !1) : C, _ = (e) => lo(e, !1, p), g = p.onStop = () => {
		let e = so.get(p);
		if (e) {
			un();
			try {
				if (l) l(e, 4);
				else for (let t of e) t();
			} finally {
				dn();
			}
			so.delete(p);
		}
	}, u && (p.onStop = () => {
		g(), u();
	}), t ? r ? C(!0) : S = p.run() : o ? o(C.bind(null, !0), !0) : p.run(), x.pause = p.pause.bind(p), x.resume = p.resume.bind(p), x.stop = x, x;
}
function fo(e, t = 1e400, n) {
	if (t <= 0 || !v(e) || e.__v_skip || ((n ||= /* @__PURE__ */ new Map()).get(e) || 0) >= t) return e;
	if (n.set(e, t), t--, /* @__PURE__ */ B(e)) fo(e.value, t, n);
	else if (d(e)) {
		if (/* @__PURE__ */ ra(e) && !/* @__PURE__ */ ia(e) && !/* @__PURE__ */ L(e)) {
			let r = /* @__PURE__ */ R(e);
			I(r, "iterate", nr);
			for (let e = 0; e < r.length; e++) {
				let i = r[e];
				fo(/* @__PURE__ */ B(i) ? i : z(i), t, n);
			}
		} else for (let r = 0; r < e.length; r++) fo(e[r], t, n);
	} else if (p(e) || f(e)) e.forEach((e) => {
		fo(e, t, n);
	});
	else if (S(e)) {
		for (let r in e) fo(e[r], t, n);
		let r = /* @__PURE__ */ R(e);
		for (let i of Object.getOwnPropertySymbols(r)) Object.prototype.propertyIsEnumerable.call(r, i) && fo(e[i], t, n);
	}
	return e;
}
// node_modules/@vue/runtime-core/dist/runtime-core.esm-bundler.js
function po(e, t, n, r) {
	try {
		return r ? e(...r) : e();
	} catch (e) {
		ho(e, t, n);
	}
}
function mo(e, t, n, r) {
	if (h(e)) {
		let i = po(e, t, n, r);
		return i && y(i) && i.catch((e) => {
			ho(e, t, n, void 0, !0);
		}), i;
	}
	if (d(e)) {
		let i = [];
		for (let a = 0; a < e.length; a++) i.push(mo(e[a], t, n, r));
		return i;
	}
}
function ho(e, t, n, r = !0, i = !1) {
	let a = t ? t.vnode : null, { errorHandler: o, throwUnhandledErrorInProduction: s } = t && t.appContext.config || T;
	if (t) {
		let r = t.parent, a = t.proxy, s = `https://vuejs.org/error-reference/#runtime-${n}`;
		for (; r;) {
			let t = r.ec;
			if (t && !r.isUnmounted && (!i || r.scope.active)) {
				for (let n = 0; n < t.length; n++) if (t[n](e, a, s) === !1) return;
			}
			r = r.parent;
		}
		if (o) {
			un(), po(o, null, 10, [
				e,
				a,
				s
			]), dn();
			return;
		}
	}
	go(e, n, a, r, s);
}
function go(e, t, n, r = !0, i = !1) {
	if (i) throw e;
	console.error(e);
}
var V = [], _o = -1, es = [], ts = null, ns = 0, rs = /* @__PURE__ */ Promise.resolve(), is = null;
function as(e) {
	let t = is || rs;
	return e ? t.then(this ? e.bind(this) : e) : t;
}
function os(e, t = _o + 1, n = !0) {
	let r = V.length;
	for (; t < r;) {
		let i = t + r >>> 1, a = V[i], o = fs(a);
		o < e || n && o === e && a.flags & 2 ? t = i + 1 : r = i;
	}
	return t;
}
function ss(e) {
	if (!(e.flags & 1)) {
		let t = fs(e), n = V[V.length - 1];
		!n || !(e.flags & 2) && t >= fs(n) ? V.push(e) : V.splice(os(t), 0, e), e.flags |= 1, cs();
	}
}
function cs() {
	is ||= rs.then(ps);
}
function ls(e, t, n, r = _o + 1) {
	for (e && (r = os(e.uid, r, !1)); r < V.length; r++) {
		let n = V[r];
		if (n && n.flags & 2) {
			if (e && n.id !== e.uid) {
				if (fs(n) > e.uid) break;
				continue;
			}
			if (t !== void 0 && !(n.id >= t)) continue;
			V.splice(r, 1), r = e ? r - 1 : _o, n.flags & 4 && (n.flags &= -2), n(), n.flags & 4 || (n.flags &= -2);
		} else if (e && n && fs(n) >= e.uid) break;
	}
}
function us(e, t, n = 0) {
	if (es.length) {
		let e = es, r = 0;
		if (t) {
			e = [];
			for (let i = 0; i < es.length; i++) {
				let a = es[i];
				(a.i === void 0 ? t.has(a) : !a.i || a.i.uid < n) ? es[r++] = a : e.push(a);
			}
		}
		let i = [...new Set(e)].sort((e, t) => fs(e) - fs(t));
		if (es.length = r, ts) {
			for (let e = 0; e < i.length; e++) ts.push(i[e]);
			return;
		}
		for (ts = i, ns = 0; ns < ts.length; ns++) {
			let e = ts[ns];
			e.flags & 4 && (e.flags &= -2), e.flags & 8 || e(), e.flags &= -2;
		}
		ts = null, ns = 0;
	}
}
var ds = !1, fs = (e) => e.id == null ? e.flags & 2 ? -1 : 1e400 : e.id;
function ps(e) {
	try {
		for (_o = 0; _o < V.length; _o++) {
			let e = V[_o];
			e && !(e.flags & 8) && (e.flags & 4 && (e.flags &= -2), po(e, e.i, e.i ? 15 : 14), e.flags & 4 || (e.flags &= -2));
		}
	} finally {
		for (; _o < V.length; _o++) {
			let e = V[_o];
			e && (e.flags &= -2);
		}
		_o = -1, V.length = 0, us(e), is = null, (V.length || es.length) && ps(e);
	}
}
var H = null, ms = null;
function hs(e) {
	let t = H;
	return H = e, ms = e && e.type.__scopeId || null, t;
}
function gs(e, t = H, n) {
	if (!t || e._n) return e;
	let r = (...n) => {
		r._d && im(-1);
		let i = hs(t), a = em.length, o;
		try {
			o = e(...n);
		} finally {
			for (let e = em.length; e > a; e--) nm();
			hs(i), r._d && im(1);
		}
		return o;
	};
	return r._n = !0, r._c = !0, r._d = !0, r;
}
function _s(e, t) {
	if (H === null) return e;
	let n = eg(H), r = e.dirs ||= [];
	for (let e = 0; e < t.length; e++) {
		let i = t[e], a = i[0], o = i[1], s = i[2], c = i[3] === void 0 ? T : i[3];
		a && (h(a) && (a = {
			mounted: a,
			updated: a
		}), a.deep && fo(o), r.push({
			dir: a,
			instance: n,
			value: o,
			oldValue: void 0,
			arg: s,
			modifiers: c
		}));
	}
	return e;
}
function ec(e, t, n, r) {
	let i = e;
	if (r === "beforeMount") e._mount = e;
	else if (r === "beforeUpdate") {
		let n = t && t._mount;
		n && (n._latest = e, e._mount = n);
	} else if (r === "mounted") {
		let t = e._latest;
		e._mount = e._latest = void 0, t && (i = t, t._mount = void 0);
	}
	let a = i.dirs, o = t && t.dirs;
	for (let c = 0; c < a.length; c++) {
		let l = a[c];
		o ? l.oldValue = o[c].value : r === "mounted" && l.oldValue !== void 0 && (l = s({}, l, { oldValue: void 0 }));
		let u = l.dir[r];
		u && (un(), mo(u, n, 8, [
			e.el,
			l,
			i,
			t
		]), dn());
	}
}
function tc(e, t) {
	if (Y) {
		let n = Y.provides, r = Y.parent && Y.parent.provides;
		r === n && (n = Y.provides = Object.create(r)), n[e] = t;
	}
}
function nc(e, t, n = !1) {
	let r = oh();
	if (r || dd) {
		let i = dd ? dd._context.provides : r ? r.parent == null || r.ce ? r.vnode.appContext && r.vnode.appContext.provides : r.parent.provides : void 0;
		if (i && e in i) return i[e];
		if (arguments.length > 1) return n && h(t) ? t.call(r && r.proxy) : t;
	}
}
var rc = /* @__PURE__ */ Symbol.for("v-scx"), ic = () => nc(rc);
function ac(e, t, n) {
	return oc(e, t, n);
}
function oc(e, t, n = T) {
	let { immediate: r, deep: i, flush: a, once: o } = n, c = s({}, n), l = t && r || !t && a !== "post", u;
	if (fh) {
		if (a === "sync") {
			let e = ic();
			u = e.__watcherHandles ||= [];
		} else if (!l) {
			let e = () => {};
			return e.stop = fe, e.resume = fe, e.pause = fe, e;
		}
	}
	let d = Y, f;
	if (d && ct() !== d.scope) {
		if (d.scope.active) {
			let e = d.scope.run(() => new st());
			e.run(() => lt(() => Promise.resolve().then(() => {
				d = null, f && (f.i = null);
			}))), c.onStop = () => e.stop();
		} else d = null;
	}
	c.call = (e, t, n) => mo(e, d, t, n);
	let p = !1;
	a === "post" ? c.scheduler = (e) => {
		e.i = d, W(e, d && d.suspense);
	} : a !== "sync" && (p = !0, c.scheduler = (e, t) => {
		t ? e() : ss(e);
	}), c.augmentJob = (e) => {
		f = e, t && (e.flags |= 4), p && (e.flags |= 2, d && (e.id = d.uid, e.i = d));
	};
	let m = uo(e, t, c);
	return fh && (u ? u.push(m) : l && m()), m;
}
function sc(e, t, n) {
	let r = this.proxy, i = g(e) ? e.includes(".") ? cc(r, e) : () => r[e] : e.bind(r, r), a;
	h(t) ? a = t : (a = t.handler, n = t);
	let o = lh(this), s = oc(i, a.bind(r), n);
	return o(), s;
}
function cc(e, t) {
	let n = t.split(".");
	return () => {
		let t = e;
		for (let e = 0; e < n.length && t; e++) t = t[n[e]];
		return t;
	};
}
var lc = /* @__PURE__ */ Symbol("_vte"), uc = (e) => e.__isTeleport, dc = /* @__PURE__ */ Symbol("_leaveCb");
function fc(e) {
	if (!sl(e)) return uc(e.type) && e.children ? function(e) {
		let t = e[0];
		if (e.length > 1) {
			for (let n of e) if (n.type !== K) {
				t = n;
				break;
			}
		}
		return t;
	}(e.children) : e;
	if (e.component) return e.component.subTree;
	let { shapeFlag: t, children: n } = e;
	if (n) {
		if (t & 16) return n[0];
		if (t & 32 && h(n.default)) return n.default();
	}
}
function pc(e, t) {
	if (e.shapeFlag & 6 && e.component) {
		e.transition = t;
		let n = e.component.subTree;
		pc(uc(n.type) && fc(n) || n, t);
	} else if (e.shapeFlag & 128) {
		let n = e.suspense;
		if (n) {
			let e = n.isHydrating ? n.pendingBranch : n.activeBranch;
			e && pc(e, t.clone(e));
		} else e.ssContent.transition = t.clone(e.ssContent), e.ssFallback.transition = t.clone(e.ssFallback);
	} else if (e.transition = t, e.type === G && d(e.children)) {
		let n = tf(e.children, !1);
		n && pc(n, t);
	}
}
function mc(e) {
	if (e.component) return mc(e.component.subTree);
	if (e.type === G) {
		let t = d(e.children) && tf(e.children, !1);
		return t ? mc(t) : void 0;
	}
	if (e.type !== K) return e;
}
// @__NO_SIDE_EFFECTS__
function hc(e, t) {
	return h(e) ? /* @__PURE__ */ s({ name: e.name }, t, { setup: e }) : e;
}
function gc(e) {
	e.ids = [
		e.ids[0] + e.ids[2]++ + "-",
		0,
		0
	];
}
function _c(e, t) {
	let n;
	return !!((n = Object.getOwnPropertyDescriptor(e, t)) && !n.configurable);
}
var el = /* @__PURE__ */ new WeakMap();
function tl(e, t, n, r, a = !1) {
	if (d(e)) {
		e.forEach((e, i) => tl(e, t && (d(t) ? t[i] : t), n, r, a));
		return;
	}
	if (il(r) && !a) {
		r.shapeFlag & 512 && r.type.__asyncResolved && r.component.subTree.component && tl(e, t, n, r.component.subTree);
		return;
	}
	let o = r.shapeFlag & 4 ? eg(r.component) : r.el, s = a ? null : o, { i: l, r: f } = e, p = t && t.r, m = l.refs === T ? l.refs = {} : l.refs, _ = l.setupState, v = /* @__PURE__ */ R(_), y = _ === T ? i : (e) => !_c(m, e) && u(v, e), b = (e, t) => !(t && _c(m, t));
	if (p != null && p !== f && (nl(t), g(p) ? (m[p] = null, y(p) && (_[p] = null)) : /* @__PURE__ */ B(p) && (b(p, t.k) && (p.value = null), t.k && (m[t.k] = null))), h(f)) po(f, l, 12, [s, m]);
	else {
		let t = g(f), r = /* @__PURE__ */ B(f);
		if (t || r) {
			let i = () => {
				if (e.f) {
					let n = t ? y(f) ? _[f] : m[f] : b(f) || !e.k ? f.value : m[e.k];
					if (a) d(n) && c(n, o);
					else if (d(n)) n.includes(o) || n.push(o);
					else if (t) m[f] = [o], y(f) && (_[f] = m[f]);
					else {
						let t = [o];
						b(f, e.k) && (f.value = t), e.k && (m[e.k] = t);
					}
				} else t ? (m[f] = s, y(f) && (_[f] = s)) : r && (b(f, e.k) && (f.value = s), e.k && (m[e.k] = s));
			};
			if (s) {
				let t = () => {
					i(), el.delete(e);
				};
				t.id = -1, el.set(e, t), W(t, n);
			} else nl(e), i();
		}
	}
}
function nl(e) {
	let t = el.get(e);
	t && (t.flags |= 8, el.delete(e));
}
var rl = (e) => e.nodeType === 8;
le().requestIdleCallback, le().cancelIdleCallback;
var il = (e) => !!e.type.__asyncLoader;
// @__NO_SIDE_EFFECTS__
function al(e) {
	h(e) && (e = { loader: e });
	let { loader: t, loadingComponent: n, errorComponent: r, delay: i = 200, hydrate: a, timeout: o, suspensible: s = !0, onError: c } = e, l = null, u, d = 0, f = () => {
		let e;
		return l || (e = l = t().catch((e) => {
			if (e = e instanceof Error ? e : Error(String(e)), c) return new Promise((t, n) => {
				c(e, () => t((d++, l = null, f())), () => n(e), d + 1);
			});
			throw e;
		}).then((t) => e !== l && l ? l : (t && (t.__esModule || t[Symbol.toStringTag] === "Module") && (t = t.default), u = t, t)));
	};
	return /* @__PURE__ */ hc({
		name: "AsyncComponentWrapper",
		__asyncLoader: f,
		__asyncHydrate(e, t, n) {
			let r = e.isConnected, i = !1;
			(t.bu ||= []).push(() => i = !0);
			let o = () => {
				i || !e.parentNode || r && !e.isConnected || n();
			}, s = a ? () => {
				let n = a(o, (t) => function(e, t) {
					if (rl(e) && e.data === "[") {
						let n = 1, r = e.nextSibling;
						for (; r;) {
							if (r.nodeType === 1) {
								if (t(r) === !1) break;
							} else if (rl(r)) {
								if (r.data === "]") {
									if (--n === 0) break;
								} else r.data === "[" && n++;
							}
							r = r.nextSibling;
						}
					} else t(e);
				}(e, t));
				n && (t.bum ||= []).push(n);
			} : o;
			u ? s() : f().then(() => !t.isUnmounted && s());
		},
		get __asyncResolved() {
			return u;
		},
		setup() {
			let e = Y;
			if (gc(e), u) return () => ol(u, e);
			let t = (t) => {
				l = null, ho(t, e, 13, !r, !0);
			};
			if (s && e.suspense || fh) return f().then((t) => () => ol(t, e)).catch((e) => (t(e), () => r ? J(r, { error: e }) : null));
			let a = /* @__PURE__ */ sa(!1), c = /* @__PURE__ */ sa(), d = /* @__PURE__ */ sa(!!i), p, m;
			return lt(() => {
				p != null && clearTimeout(p), m != null && clearTimeout(m);
			}), i && (m = setTimeout(() => {
				e.isUnmounted || (d.value = !1);
			}, i)), o != null && (p = setTimeout(() => {
				if (!e.isUnmounted && !a.value && !c.value) {
					let e = /* @__PURE__ */ Error(`Async component timed out after ${o}ms.`);
					t(e), c.value = e;
				}
			}, o)), f().then(() => {
				e.isUnmounted || (a.value = !0, e.parent && sl(e.parent.vnode) && e.parent.update());
			}).catch((n) => {
				e.isUnmounted ? l = null : (t(n), c.value = n);
			}), () => {
				if (a.value && u) return ol(u, e);
				if (c.value && r) return J(r, { error: c.value });
				if (n && !d.value) return ol(n, e);
			};
		}
	});
}
function ol(e, t) {
	let { ref: n, props: r, children: i, ce: a } = t.vnode, o = J(e, r, i);
	return o.ref = n, o.ce = a, delete t.vnode.ce, o;
}
var sl = (e) => e.type.__isKeepAlive;
function cl(e, t) {
	ul(e, "a", t);
}
function ll(e, t) {
	ul(e, "da", t);
}
function ul(e, t, n = Y) {
	let r = e.__wdc ||= () => {
		let t = n;
		for (; t;) {
			if (t.isDeactivated) return;
			t = t.parent;
		}
		return e();
	};
	if (fl(t, r, n), n) {
		let e = n.parent;
		for (; e && e.parent;) sl(e.parent.vnode) && dl(r, t, n, e), e = e.parent;
	}
}
function dl(e, t, n, r) {
	let i = fl(t, e, r, !0), a = fl("um", () => c(r[t], i), n);
	a.flags = 16;
}
function fl(e, t, n = Y, r = !1) {
	if (n) {
		let i = n[e] || (n[e] = []), a = t.__weh ||= (...r) => {
			un();
			let i = lh(n), a = mo(t, n, e, r);
			return i(), dn(), a;
		};
		return r ? i.unshift(a) : i.push(a), a;
	}
}
var pl = (e) => (t, n = Y) => {
	fh && e !== "sp" || fl(e, (...e) => t(...e), n);
}, ml = pl("bm"), hl = pl("m"), gl = pl("bu"), _l = pl("u"), eu = pl("bum"), tu = pl("um"), nu = pl("sp"), ru = pl("rtg"), iu = pl("rtc");
function au(e, t = Y) {
	fl("ec", e, t);
}
var ou = /* @__PURE__ */ Symbol.for("v-ndc");
function su(e, t, n, r) {
	let i, a = n && n[r], o = d(e);
	if (o || g(e)) {
		let n = o && /* @__PURE__ */ ra(e), r = !1, s = !1;
		n && (r = !/* @__PURE__ */ L(e), s = /* @__PURE__ */ ia(e), e = ar(e)), i = Array(e.length);
		for (let n = 0, o = e.length; n < o; n++) i[n] = t(r ? s ? oa(z(e[n])) : z(e[n]) : e[n], n, void 0, a && a[n]);
	} else if (typeof e == "number") {
		if (!Number.isInteger(e) || e < 0) i = [];
		else {
			i = Array(e);
			for (let n = 0; n < e; n++) i[n] = t(n + 1, n, void 0, a && a[n]);
		}
	} else if (v(e)) {
		if (e[Symbol.iterator]) i = Array.from(e, (e, n) => t(e, n, void 0, a && a[n]));
		else {
			let n = Object.keys(e);
			i = Array(n.length);
			for (let r = 0, o = n.length; r < o; r++) {
				let o = n[r];
				i[r] = t(e[o], o, r, a && a[r]);
			}
		}
	} else i = [];
	return n && (n[r] = i), i;
}
function cu(e, t, n, r, i, a) {
	if (n ??= {}, H.ce || H.parent && il(H.parent) && H.parent.ce) {
		let e = a != null && n.key == null ? s({}, n, { key: a }) : n, i = Object.keys(e).length > 0;
		return t !== "default" && (e.name = t), tm(), sm(G, null, [J("slot", e, r && r())], i ? -2 : 64);
	}
	let o = e[t];
	o && o._c && (o._d = !1);
	let c = em.length, l;
	tm();
	try {
		let i = o && lu(o(n)), s = n.key || a || i && i.key;
		l = sm(G, { key: (s && !_(s) ? s : `_${t}`) + (!i && r ? "_fb" : "") }, i || (r ? r() : []), i && e._ === 1 ? 64 : -2);
	} catch (e) {
		for (let e = em.length; e > c; e--) nm();
		throw e;
	} finally {
		o && o._c && (o._d = !0);
	}
	return !i && l.scopeId && (l.slotScopeIds = [l.scopeId + "-s"]), l;
}
function lu(e) {
	return e.some((e) => !cm(e) || !(e.type === K || e.type === G && !lu(e.children))) ? e : null;
}
var uu = (e) => e ? dh(e) ? eg(e) : uu(e.parent) : null, du = /* @__PURE__ */ s(/* @__PURE__ */ Object.create(null), {
	$: (e) => e,
	$el: (e) => e.vnode.el,
	$data: (e) => e.data,
	$props: (e) => e.props,
	$attrs: (e) => e.attrs,
	$slots: (e) => e.slots,
	$refs: (e) => e.refs,
	$parent: (e) => uu(e.parent),
	$root: (e) => uu(e.root),
	$host: (e) => e.ce,
	$emit: (e) => e.emit,
	$options: (e) => nd(e),
	$forceUpdate: (e) => e.f ||= () => {
		ss(e.update);
	},
	$nextTick: (e) => e.n ||= as.bind(e.proxy),
	$watch: (e) => sc.bind(e)
}), fu = (e, t) => e !== T && !e.__isScriptSetup && u(e, t), pu = {
	get({ _: e }, t) {
		if (t === "__v_skip") return !0;
		let { ctx: n, setupState: r, data: i, props: a, accessCache: o, type: s, appContext: c } = e;
		if (t[0] !== "$") {
			let e = o[t];
			if (e !== void 0) switch (e) {
				case 1: return r[t];
				case 2: return i[t];
				case 4: return n[t];
				case 3: return a[t];
			}
			else if (fu(r, t)) return o[t] = 1, r[t];
			else if (i !== T && u(i, t)) return o[t] = 2, i[t];
			else if (u(a, t)) return o[t] = 3, a[t];
			else if (n !== T && u(n, t)) return o[t] = 4, n[t];
			else hu && (o[t] = 0);
		}
		let l = du[t], d, f;
		if (l) return t === "$attrs" && I(e.attrs, "get", ""), l(e);
		if ((d = s.__cssModules) && (d = d[t])) return d;
		if (n !== T && u(n, t)) return o[t] = 4, n[t];
		if (f = c.config.globalProperties, u(f, t)) return f[t];
	},
	set({ _: e }, t, n) {
		let { data: r, setupState: i, ctx: a } = e;
		return fu(i, t) ? (i[t] = n, !0) : r !== T && u(r, t) ? (r[t] = n, !0) : u(e.props, t) || t[0] === "$" && t.slice(1) in e ? !1 : (a[t] = n, !0);
	},
	has({ _: { data: e, setupState: t, accessCache: n, ctx: r, appContext: i, props: a, type: o } }, s) {
		let c;
		return !!(n[s] || e !== T && s[0] !== "$" && u(e, s) || fu(t, s) || u(a, s) || u(r, s) || u(du, s) || u(i.config.globalProperties, s) || (c = o.__cssModules) && c[s]);
	},
	defineProperty(e, t, n) {
		return n.get == null ? u(n, "value") && this.set(e, t, n.value, null) : e._.accessCache[t] = 0, Reflect.defineProperty(e, t, n);
	}
};
function mu(e) {
	return d(e) ? e.reduce((e, t) => (e[t] = null, e), {}) : e;
}
var hu = !0;
function gu(e) {
	let t = nd(e), n = e.proxy, r = e.ctx;
	hu = !1, t.beforeCreate && ed(t.beforeCreate, e, "bc");
	let { data: i, computed: a, methods: o, watch: s, provide: c, inject: l, created: u, beforeMount: f, mounted: p, beforeUpdate: m, updated: g, activated: _, deactivated: y, beforeDestroy: b, beforeUnmount: x, destroyed: ee, unmounted: S, render: C, renderTracked: w, renderTriggered: te, errorCaptured: T, serverPrefetch: ne, expose: E, inheritAttrs: re, components: D, directives: O, filters: ie } = t;
	if (l && _u(l, r, null), o) for (let e in o) {
		let t = o[e];
		h(t) && (r[e] = t.bind(n));
	}
	if (i) {
		let t = i.call(n, n);
		v(t) && (e.data = /* @__PURE__ */ ea(t));
	}
	if (hu = !0, a) for (let e in a) {
		let t = a[e], i = tg({
			get: h(t) ? t.bind(n, n) : h(t.get) ? t.get.bind(n, n) : fe,
			set: !h(t) && h(t.set) ? t.set.bind(n) : fe
		});
		Object.defineProperty(r, e, {
			enumerable: !0,
			configurable: !0,
			get: () => i.value,
			set: (e) => i.value = e
		});
	}
	if (s) for (let e in s) td(s[e], r, n, e);
	if (c) {
		let e = h(c) ? c.call(n) : c;
		Reflect.ownKeys(e).forEach((t) => {
			tc(t, e[t]);
		});
	}
	function k(e, t) {
		d(t) ? t.forEach((t) => e(t.bind(n))) : t && e(t.bind(n));
	}
	if (u && ed(u, e, "c"), k(ml, f), k(hl, p), k(gl, m), k(_l, g), k(cl, _), k(ll, y), k(au, T), k(iu, w), k(ru, te), k(eu, x), k(tu, S), k(nu, ne), d(E)) {
		if (E.length) {
			let t = e.exposed ||= {};
			E.forEach((e) => {
				Object.defineProperty(t, e, {
					get: () => n[e],
					set: (t) => n[e] = t,
					enumerable: !0
				});
			});
		} else e.exposed ||= {};
	}
	C && e.render === fe && (e.render = C), re != null && (e.inheritAttrs = re), D && (e.components = D), O && (e.directives = O), ne && gc(e);
}
function _u(e, t, n = fe) {
	d(e) && (e = od(e));
	for (let n in e) {
		let r = e[n], i;
		i = v(r) ? "default" in r ? nc(r.from || n, r.default, !0) : nc(r.from || n) : nc(r), /* @__PURE__ */ B(i) ? Object.defineProperty(t, n, {
			enumerable: !0,
			configurable: !0,
			get: () => i.value,
			set: (e) => i.value = e
		}) : t[n] = i;
	}
}
function ed(e, t, n) {
	mo(d(e) ? e.map((e) => e.bind(t.proxy)) : e.bind(t.proxy), t, n);
}
function td(e, t, n, r) {
	let i = r.includes(".") ? cc(n, r) : () => n[r];
	if (g(e)) {
		let n = t[e];
		h(n) && ac(i, n);
	} else if (h(e)) ac(i, e.bind(n));
	else if (v(e)) {
		if (d(e)) e.forEach((e) => td(e, t, n, r));
		else {
			let r = h(e.handler) ? e.handler.bind(n) : t[e.handler];
			h(r) && ac(i, r, e);
		}
	}
}
function nd(e) {
	let t = e.type, { mixins: n, extends: r } = t, { mixins: i, optionsCache: a, config: { optionMergeStrategies: o } } = e.appContext, s = a.get(t), c;
	return s ? c = s : !i.length && !n && !r ? c = t : (c = {}, i.length && i.forEach((e) => rd(c, e, o, !0)), rd(c, t, o)), v(t) && a.set(t, c), c;
}
function rd(e, t, n, r = !1) {
	let { mixins: i, extends: a } = t;
	a && rd(e, a, n, !0), i && i.forEach((t) => rd(e, t, n, !0));
	for (let i in t) if (!(r && i === "expose")) {
		let r = id[i] || n && n[i];
		e[i] = r ? r(e[i], t[i]) : t[i];
	}
	return e;
}
var id = {
	data: ad,
	props: cd,
	emits: cd,
	methods: sd,
	computed: sd,
	beforeCreate: U,
	created: U,
	beforeMount: U,
	mounted: U,
	beforeUpdate: U,
	updated: U,
	beforeDestroy: U,
	beforeUnmount: U,
	destroyed: U,
	unmounted: U,
	activated: U,
	deactivated: U,
	errorCaptured: U,
	serverPrefetch: U,
	components: sd,
	directives: sd,
	watch: function(e, t) {
		if (!e) return t;
		if (!t) return e;
		let n = s(/* @__PURE__ */ Object.create(null), e);
		for (let r in t) n[r] = U(e[r], t[r]);
		return n;
	},
	provide: ad,
	inject: function(e, t) {
		return sd(od(e), od(t));
	}
};
function ad(e, t) {
	return t ? e ? function() {
		return s(h(e) ? e.call(this, this) : e, h(t) ? t.call(this, this) : t);
	} : t : e;
}
function od(e) {
	if (d(e)) {
		let t = {};
		for (let n = 0; n < e.length; n++) t[e[n]] = e[n];
		return t;
	}
	return e;
}
function U(e, t) {
	return e ? [...new Set([].concat(e, t))] : t;
}
function sd(e, t) {
	return e ? s(/* @__PURE__ */ Object.create(null), e, t) : t;
}
function cd(e, t) {
	return e ? d(e) && d(t) ? [.../* @__PURE__ */ new Set([...e, ...t])] : s(/* @__PURE__ */ Object.create(null), mu(e), mu(t ?? {})) : t;
}
function ld() {
	return {
		app: null,
		config: {
			isNativeTag: i,
			performance: !1,
			globalProperties: {},
			optionMergeStrategies: {},
			errorHandler: void 0,
			warnHandler: void 0,
			compilerOptions: {}
		},
		mixins: [],
		components: {},
		directives: {},
		provides: /* @__PURE__ */ Object.create(null),
		optionsCache: /* @__PURE__ */ new WeakMap(),
		propsCache: /* @__PURE__ */ new WeakMap(),
		emitsCache: /* @__PURE__ */ new WeakMap()
	};
}
var ud = 0, dd = null;
function fd(e, t, n = T) {
	let r = oh(), i = E(t), a = D(t), o = pd(e, i), s = function(e) {
		return new ga(e);
	}((o, s) => {
		let c, l = T, u;
		return function(e, t) {
			return oc(e, null, { flush: "sync" });
		}(() => {
			let t = e[i];
			k(c, t) && (c = t, s());
		}), {
			get() {
				return o(), n.get ? n.get(c) : c;
			},
			set(e) {
				let o = n.set ? n.set(e) : e;
				if (!k(o, c) && !(l !== T && k(e, l))) return;
				let d = r.vnode.props, f = !!(d && (t in d || i in d || a in d) && (`onUpdate:${t}` in d || `onUpdate:${i}` in d || `onUpdate:${a}` in d));
				f || (c = e, s()), r.emit(`update:${t}`, o), k(e, l) && (k(e, o) && !k(o, u) || f && l !== T && !k(o, c)) && s(), l = e, u = o;
			}
		};
	});
	return s[Symbol.iterator] = () => {
		let e = 0;
		return { next() {
			return e < 2 ? {
				value: e++ ? o || T : s,
				done: !1
			} : { done: !0 };
		} };
	}, s;
}
var pd = (e, t) => t === "modelValue" || t === "model-value" ? e.modelModifiers : e[`${t}Modifiers`] || e[`${E(t)}Modifiers`] || e[`${D(t)}Modifiers`];
function md(e, t, ...n) {
	if (e.isUnmounted) return;
	let r = e.vnode.props || T, i = n, a = t.startsWith("update:"), o = a && pd(r, t.slice(7));
	o && (o.trim && (i = n.map((e) => g(e) ? e.trim() : e)), o.number && (i = i.map(oe)));
	let s, c = r[s = ie(t)] || r[s = ie(E(t))];
	!c && a && (c = r[s = ie(D(t))]), c && mo(c, e, 6, i);
	let l = r[s + "Once"];
	if (l) {
		if (!e.emitted) e.emitted = {};
		else if (e.emitted[s]) return;
		e.emitted[s] = !0, mo(l, e, 6, i);
	}
}
var hd = /* @__PURE__ */ new WeakMap();
function gd(e, t, n = !1) {
	let r = n ? hd : t.emitsCache, i = r.get(e);
	if (i !== void 0) return i;
	let a = e.emits, o = {}, c = !1;
	if (!h(e)) {
		let r = (e) => {
			let n = gd(e, t, !0);
			n && (c = !0, s(o, n));
		};
		!n && t.mixins.length && t.mixins.forEach(r), e.extends && r(e.extends), e.mixins && e.mixins.forEach(r);
	}
	return !a && !c ? (v(e) && r.set(e, null), null) : (d(a) ? a.forEach((e) => o[e] = null) : s(o, a), v(e) && r.set(e, o), o);
}
function _d(e, t) {
	return !e || !a(t) ? !1 : (t = t.slice(2), t = t === "Once" ? t : t.replace(/Once$/, ""), u(e, t[0].toLowerCase() + t.slice(1)) || u(e, D(t)) || u(e, t));
}
function ef(e) {
	let { type: t, vnode: n, proxy: r, withProxy: i, propsOptions: [a], slots: s, attrs: c, emit: l, render: u, renderCache: d, props: f, data: p, setupState: m, ctx: h, inheritAttrs: g } = e, _ = hs(e), v, y;
	try {
		if (n.shapeFlag & 4) {
			let e = i || r;
			v = _m(u.call(e, e, d, f, m, p, h)), y = c;
		} else {
			let e = t;
			v = _m(e.length > 1 ? e(f, {
				attrs: c,
				slots: s,
				emit: l
			}) : e(f, null)), y = t.props ? c : nf(c);
		}
	} catch (t) {
		em.length = 0, ho(t, e, 1), v = J(K);
	}
	let b = v;
	if (y && g !== !1) {
		let e = Object.keys(y), { shapeFlag: t } = b;
		e.length && t & 7 && (a && e.some(o) && (y = rf(y, a)), b = pm(b, y, !1, !0));
	}
	return n.dirs && (b = pm(b, null, !1, !0), b.dirs = b.dirs ? b.dirs.concat(n.dirs) : n.dirs), n.transition && pc(uc(b.type) && fc(b) || b, n.transition), v = b, hs(_), v;
}
function tf(e, t = !0) {
	let n;
	for (let t = 0; t < e.length; t++) {
		let r = e[t];
		if (cm(r)) {
			if (r.type !== K || r.children === "v-if") {
				if (n) return;
				n = r;
			}
		} else return;
	}
	return n;
}
var nf = (e) => {
	let t;
	for (let n in e) (n === "class" || n === "style" || a(n)) && ((t ||= {})[n] = e[n]);
	return t;
}, rf = (e, t) => {
	let n = {};
	for (let r in e) o(r) && r.slice(9) in t || (n[r] = e[r]);
	return n;
};
function af(e, t, n) {
	let r = Object.keys(t);
	if (r.length !== Object.keys(e).length) return !0;
	for (let i = 0; i < r.length; i++) {
		let a = r[i];
		if (!u(e, a) || of(t, e, a) && !_d(n, a)) return !0;
	}
	return !1;
}
function of(e, t, n) {
	let r = e[n], i = t[n];
	return n === "style" && v(r) && v(i) ? !et(r, i) : r !== i;
}
function sf({ vnode: e, parent: t, suspense: n }, r) {
	for (; t;) {
		let n = t.subTree;
		if (n.suspense && n.suspense.activeBranch === e) {
			if (n.suspense.leavePlaceholder) return;
			n.suspense.vnode.el = n.el = r, e = n;
		}
		if (n === e) (e = t.vnode).el = r, t = t.parent;
		else break;
	}
	n && n.activeBranch === e && !n.leavePlaceholder && (n.vnode.el = r);
}
var cf = {}, lf = () => Object.create(cf), uf = (e) => Object.getPrototypeOf(e) === cf;
function df(e, t, n, r = !1) {
	let i = {}, a = lf();
	e.propsDefaults = /* @__PURE__ */ Object.create(null), ff(e, t, i, a);
	for (let t in e.propsOptions[0]) t in i || (i[t] = void 0);
	e.props = n ? r ? i : /* @__PURE__ */ function(e) {
		return na(e, !1, ai, fi, hi);
	}(i) : e.type.props ? i : a, e.attrs = a;
}
function ff(e, t, n, r) {
	let [i, a] = e.propsOptions, o = !1, s;
	if (t) for (let c in t) {
		if (w(c)) continue;
		let l = t[c], d;
		i && u(i, d = E(c)) ? !a || !a.includes(d) ? n[d] = l : (s ||= {})[d] = l : _d(e.emitsOptions, c) || c in r && l === r[c] || (r[c] = l, o = !0);
	}
	if (a) {
		let t = /* @__PURE__ */ R(n), r = s || T;
		for (let o = 0; o < a.length; o++) {
			let s = a[o];
			n[s] = pf(i, t, s, r[s], e, !u(r, s));
		}
	}
	return o;
}
function pf(e, t, n, r, i, a) {
	let o = e[n];
	if (o != null) {
		let e = u(o, "default");
		if (e && r === void 0) {
			let e = o.default;
			if (o.type !== Function && !o.skipFactory && h(e)) {
				let { propsDefaults: a } = i;
				if (n in a) r = a[n];
				else {
					let o = lh(i);
					r = a[n] = e.call(null, t), o();
				}
			} else r = e;
			i.ce && i.ce._setProp(n, r);
		}
		o[0] && (a && !e ? r = !1 : o[1] && (r === "" || r === D(n)) && (r = !0));
	}
	return r;
}
var mf = /* @__PURE__ */ new WeakMap();
function hf(e, t, n = !1) {
	let r = n ? mf : t.propsCache, i = r.get(e);
	if (i) return i;
	let a = e.props, o = {}, c = [], l = !1;
	if (!h(e)) {
		let r = (e) => {
			l = !0;
			let [n, r] = hf(e, t, !0);
			s(o, n), r && c.push(...r);
		};
		!n && t.mixins.length && t.mixins.forEach(r), e.extends && r(e.extends), e.mixins && e.mixins.forEach(r);
	}
	if (!a && !l) return v(e) && r.set(e, se), se;
	if (d(a)) for (let e = 0; e < a.length; e++) {
		let t = E(a[e]);
		gf(t) && (o[t] = T);
	}
	else if (a) for (let e in a) {
		let t = E(e);
		if (gf(t)) {
			let n = a[e], r = o[t] = d(n) || h(n) ? { type: n } : s({}, n), i = r.type, l = !1, f = !0;
			if (d(i)) for (let e = 0; e < i.length; ++e) {
				let t = i[e], n = h(t) && t.name;
				if (n === "Boolean") {
					l = !0;
					break;
				}
				n === "String" && (f = !1);
			}
			else l = h(i) && i.name === "Boolean";
			r[0] = l, r[1] = f, (l || u(r, "default")) && c.push(t);
		}
	}
	let f = [o, c];
	return v(e) && r.set(e, f), f;
}
function gf(e) {
	return e[0] !== "$" && !w(e);
}
var _f = (e) => e === "_" || e === "_ctx" || e === "$stable", ep = (e) => d(e) ? e.map(_m) : [_m(e)], tp = (e, t, n) => {
	if (t._n) return t;
	let r = gs((...e) => ep(t(...e)), n);
	return r._c = !1, r;
}, np = (e, t, n) => {
	let r = e._ctx;
	for (let n in e) {
		if (_f(n)) continue;
		let i = e[n];
		if (h(i)) t[n] = tp(n, i, r);
		else if (i != null) {
			let e = ep(i);
			t[n] = () => e;
		}
	}
}, rp = (e, t) => {
	let n = ep(t);
	e.slots.default = () => n;
}, ip = (e, t, n) => {
	for (let r in t) (n || !_f(r)) && (e[r] = t[r]);
}, ap = (e, t, n) => {
	let r = e.slots = lf();
	if (e.vnode.shapeFlag & 32) {
		let e = t._;
		e ? (ip(r, t, n), n && A(r, "_", e, !0)) : np(t, r);
	} else t && rp(e, t);
}, op = (e, t, n) => {
	let { vnode: r, slots: i } = e, a = !0, o = T;
	if (r.shapeFlag & 32) {
		let e = t._;
		e ? n && e === 1 ? a = !1 : ip(i, t, n) : (a = !t.$stable, np(t, i)), o = t;
	} else t && (rp(e, t), o = { default: 1 });
	if (a) for (let e in i) !_f(e) && o[e] == null && delete i[e];
}, W = function(e, t) {
	t && t.pendingBranch ? d(e) ? t.effects.push(...e) : t.effects.push(e) : function(e) {
		if (!d(e)) ts && e.id === -1 ? ts.splice(ns + 1, 0, e) : e.flags & 1 || (es.push(e), e.flags |= 1);
		else for (let t = 0; t < e.length; t++) es.push(e[t]);
		cs();
	}(e);
};
function sp(e) {
	return function(e, t) {
		let n = le();
		n.__VUE__ = !0;
		let { insert: r, remove: i, patchProp: a, createElement: o, createText: c, createComment: l, setText: d, setElementText: f, parentNode: p, nextSibling: m, setScopeId: g = fe, insertStaticContent: _ } = e, y = (e, t, n, r = null, i = null, a = null, o = void 0, s = null, c = !!t.dynamicChildren) => {
			if (e === t) return;
			e && !lm(e, t) && (r = it(e), _e(e, i, a, !0), e = null), t.patchFlag === -2 && (c = !1, t.dynamicChildren = null), t.dynamicChildren && e && e.dynamicChildren && e.dynamicChildren.hasOnce && (t.dynamicChildren === se && (t.dynamicChildren = []), t.dynamicChildren.hasOnce = !0);
			let { type: l, ref: u, shapeFlag: d } = t;
			switch (l) {
				case gp:
					b(e, t, n, r);
					break;
				case K:
					x(e, t, n, r);
					break;
				case _p:
					e ?? ee(t, n, r, o);
					break;
				case G:
					ce(e, t, n, r, i, a, o, s, c);
					break;
				default: d & 1 ? te(e, t, n, r, i, a, o, s, c) : d & 6 ? j(e, t, n, r, i, a, o, s, c) : (d & 64 || d & 128) && l.process(e, t, n, r, i, a, o, s, c, ot);
			}
			u != null && i ? tl(u, e && e.ref, a, t || e, !t) : u == null && e && e.ref != null && tl(e.ref, null, a, e, !0);
		}, b = (e, t, n, i) => {
			if (e == null) r(t.el = c(t.children), n, i);
			else {
				let n = t.el = e.el;
				t.children !== e.children && d(n, t.children);
			}
		}, x = (e, t, n, i) => {
			e == null ? r(t.el = l(t.children || ""), n, i) : t.el = e.el;
		}, ee = (e, t, n, r) => {
			[e.el, e.anchor] = _(e.children, t, n, r, e.el, e.anchor);
		}, S = ({ el: e, anchor: t }, n, i) => {
			let a;
			for (; e && e !== t;) a = m(e), r(e, n, i), e = a;
			r(t, n, i);
		}, C = ({ el: e, anchor: t }) => {
			let n;
			for (; e && e !== t;) n = m(e), i(e), e = n;
			i(t);
		}, te = (e, t, n, r, i, a, o, s, c) => {
			if (t.type === "svg" ? o = "svg" : t.type === "math" && (o = "mathml"), e == null) ne(t, n, r, i, a, o, s, c);
			else {
				let n = e.el && e.el._isVueCE ? e.el : null;
				try {
					n && n._beginPatch(), ie(e, t, i, a, o, s, c);
				} finally {
					n && n._endPatch();
				}
			}
		}, ne = (e, t, n, i, s, c, l, u) => {
			let d, p, { props: m, shapeFlag: h, transition: g, dirs: _ } = e;
			if (d = e.el = o(e.type, c, m && m.is, m), h & 8 ? f(d, e.children) : h & 16 && O(e.children, d, null, i, s, cp(e, c), l, u), _ && ec(e, null, i, "created"), re(d, e, e.scopeId, l, i), m) {
				for (let e in m) e !== "value" && !w(e) && a(d, e, null, m[e], c, i);
				"value" in m && a(d, "value", null, m.value, c), (p = m.onVnodeBeforeMount) && rh(p, i, e);
			}
			_ && ec(e, null, i, "beforeMount");
			let v = function(e, t) {
				return (!e || e && !e.pendingBranch) && t && !t.persisted;
			}(s, g);
			v ? g.beforeEnter(d) : g && !g.persisted && (d[hp] = !0), r(d, t, n), ((p = m && m.onVnodeMounted) || v || _) && W(() => {
				p && rh(p, i, e), v && g.enter(d), _ && ec(e, null, i, "mounted");
			}, s);
		}, re = (e, t, n, r, i) => {
			if (n && g(e, n), r) for (let t = 0; t < r.length; t++) g(e, r[t]);
			if (i) {
				let n = i.subTree;
				if (t === n || mp(n.type) && (n.ssContent === t || n.ssFallback === t)) {
					let t = i.vnode;
					re(e, t, t.scopeId, t.slotScopeIds, i.parent);
				}
			}
		}, O = (e, t, n, r, i, a, o, s, c = 0) => {
			for (let l = c; l < e.length; l++) {
				let c = e[l] = s ? eh(e[l]) : _m(e[l]);
				y(null, c, t, n, r, i, a, o, s);
			}
		}, ie = (e, t, n, r, i, o, s) => {
			let c = t.el = e.el, { patchFlag: l, dynamicChildren: u, dirs: d } = t;
			l |= e.patchFlag & 16;
			let p = e.props || T, m = t.props || T, h;
			if (n && lp(n, !1), (h = m.onVnodeBeforeUpdate) && rh(h, n, t, e), d && ec(t, e, n, "beforeUpdate"), n && lp(n, !0), u && (!e.dynamicChildren || e.dynamicChildren.length !== u.length) && (l = 0, s = !1, u = null), (p.innerHTML && m.innerHTML == null || p.textContent && m.textContent == null) && f(c, ""), u ? A(e.dynamicChildren, u, c, n, r, cp(t, i), o) : s || pe(e, t, c, null, n, r, cp(t, i), o, !1), l > 0) {
				if (l & 16) oe(c, p, m, n, i);
				else if (l & 2 && p.class !== m.class && a(c, "class", null, m.class, i), l & 4 && a(c, "style", p.style, m.style, i), l & 8) {
					let e = t.dynamicProps;
					for (let t = 0; t < e.length; t++) {
						let r = e[t], o = p[r], s = m[r];
						(s !== o || r === "value") && a(c, r, o, s, i, n);
					}
				}
				l & 1 && e.children !== t.children && f(c, t.children);
			} else !s && u == null && oe(c, p, m, n, i);
			((h = m.onVnodeUpdated) || d) && W(() => {
				h && rh(h, n, t, e), d && ec(t, e, n, "updated");
			}, r);
		}, A = (e, t, n, r, i, a, o) => {
			for (let s = 0; s < t.length; s++) {
				let c = e[s], l = t[s], u = c.el || pp(c), d = u && (c.type === G || !lm(c, l) || c.shapeFlag & 198) ? p(u) : n;
				y(c, l, d, null, r, i, a, o, !0);
			}
		}, oe = (e, t, n, r, i) => {
			if (t !== n) {
				if (t !== T) for (let o in t) !w(o) && !(o in n) && a(e, o, t[o], null, i, r);
				for (let o in n) {
					if (w(o)) continue;
					let s = n[o], c = t[o];
					s !== c && o !== "value" && a(e, o, c, s, i, r);
				}
				"value" in n && a(e, "value", t.value, n.value, i);
			}
		}, ce = (e, t, n, i, a, o, s, l, u) => {
			let d = t.el = e ? e.el : c(""), f = t.anchor = e ? e.anchor : c(""), { patchFlag: p, dynamicChildren: m, slotScopeIds: h } = t;
			h && (l = l ? l.concat(h) : h), e == null ? (r(d, n, i), r(f, n, i), O(t.children || [], n, f, a, o, s, l, u)) : p > 0 && p & 64 && m && e.dynamicChildren && e.dynamicChildren.length === m.length ? (A(e.dynamicChildren, m, n, a, o, s, l), (t.key != null || a && t === a.subTree) && up(e, t, !0)) : pe(e, t, n, f, a, o, s, l, u);
		}, j = (e, t, n, r, i, a, o, s, c) => {
			t.slotScopeIds = s, e == null ? t.shapeFlag & 512 ? i.ctx.activate(t, n, r, o, c) : M(t, n, r, i, a, o, c) : ue(e, t, c);
		}, M = (e, t, n, r, i, a, o) => {
			let s = e.component = function(e, t, n) {
				let r = e.type, i = (t ? t.appContext : e.appContext) || ih, a = {
					uid: ah++,
					vnode: e,
					type: r,
					parent: t,
					appContext: i,
					root: null,
					next: null,
					subTree: null,
					effect: null,
					update: null,
					job: null,
					scope: new st(!0),
					render: null,
					proxy: null,
					exposed: null,
					exposeProxy: null,
					withProxy: null,
					provides: t ? t.provides : Object.create(i.provides),
					ids: t ? t.ids : [
						"",
						0,
						0
					],
					accessCache: null,
					renderCache: [],
					components: null,
					directives: null,
					propsOptions: hf(r, i),
					emitsOptions: gd(r, i),
					emit: null,
					emitted: null,
					propsDefaults: T,
					inheritAttrs: r.inheritAttrs,
					ctx: T,
					data: T,
					props: T,
					attrs: T,
					slots: T,
					refs: T,
					setupState: T,
					setupContext: null,
					suspense: n,
					suspenseId: n ? n.pendingId : 0,
					asyncDep: null,
					asyncResolved: !1,
					isMounted: !1,
					isUnmounted: !1,
					isDeactivated: !1,
					bc: null,
					c: null,
					bm: null,
					m: null,
					bu: null,
					u: null,
					um: null,
					bum: null,
					da: null,
					a: null,
					rtg: null,
					rtc: null,
					ec: null,
					sp: null
				};
				return a.ctx = { _: a }, a.root = t ? t.root : a, a.emit = md.bind(null, a), e.ce && e.ce(a), a;
			}(e, r, i);
			if (sl(e) && (s.ctx.renderer = ot), ph(s, !1, o), s.asyncDep) {
				if (i && i.registerDep(s, de, o, a), !e.el) {
					let r = s.subTree = J(K);
					x(null, r, t, n), e.placeholder = r.el;
				}
			} else de(s, e, t, n, i, a, o);
		}, ue = (e, t, n) => {
			let r = t.component = e.component;
			if (function(e, t, n) {
				let { props: r, children: i, component: a } = e, { props: o, children: s, patchFlag: c } = t, l = a.emitsOptions;
				if (t.dirs || t.transition) return !0;
				if (n && c >= 0) {
					if (c & 1024) return !0;
					if (c & 16) return r ? af(r, o, l) : !!o;
					if (c & 8) {
						let e = t.dynamicProps;
						for (let t = 0; t < e.length; t++) {
							let n = e[t];
							if (of(o, r, n) && !_d(l, n)) return !0;
						}
					}
				} else return (i || s) && (!s || !s.$stable) ? !0 : r === o ? !1 : r ? !o || af(r, o, l) : !!o;
				return !1;
			}(e, t, n)) {
				if (r.asyncDep && !r.asyncResolved) {
					t.el = e.el, t.placeholder = e.placeholder, N(r, t, n);
					return;
				}
				r.next = t, r.update();
			} else t.el = e.el, t.placeholder = e.placeholder, r.vnode = t;
		}, de = (e, t, n, r, i, a, o) => {
			let s = () => {
				if (e.isMounted) {
					let { next: t, bu: n, u: r, parent: s, vnode: c } = e;
					{
						let n = dp(e);
						if (n) {
							t && (t.el = c.el, N(e, t, o)), n.asyncDep.then(() => {
								let t = () => {
									e.job.flags & 8 || (i && i.pendingBranch ? W(t, i) : l());
								};
								t.flags = 48, W(t, i);
							});
							return;
						}
					}
					let u = t, d;
					lp(e, !1), t ? (t.el = c.el, N(e, t, o)) : t = c, n && ae(n), (d = t.props && t.props.onVnodeBeforeUpdate) && rh(d, s, t, c), lp(e, !0);
					let f = ef(e), m = e.subTree;
					e.subTree = f;
					let h = m.shapeFlag & 1 && m.el && lm(m, f);
					y(m, f, h ? m.el : p(m.el || pp(m)), h ? null : it(m), e, i, a), t.el = f.el, u === null && sf(e, f.el), r && W(r, i), (d = t.props && t.props.onVnodeUpdated) && W(() => rh(d, s, t, c), i);
				} else {
					let o, { el: s, props: c } = t, { bm: l, m: u, parent: d, root: f, type: p } = e, m = il(t);
					if (lp(e, !1), l && ae(l), !m && (o = c && c.onVnodeBeforeMount) && rh(o, d, t), lp(e, !0), s && ct) {
						let t = () => {
							e.subTree = ef(e), ct(s, e.subTree, e, i, null);
						};
						m && p.__asyncHydrate ? p.__asyncHydrate(s, e, t) : t();
					} else {
						f.ce && f.ce._hasShadowRoot() && f.ce._injectChildStyle(p, e.parent ? e.parent.type : void 0);
						let o = e.subTree = ef(e);
						y(null, o, n, r, e, i, a), t.el = o.el;
					}
					if (u && W(u, i), !m && (o = c && c.onVnodeMounted)) {
						let e = t;
						W(() => rh(o, d, e), i);
					}
					(t.shapeFlag & 256 || d && il(d.vnode) && d.vnode.shapeFlag & 256) && e.a && W(e.a, i), e.isMounted = !0, t = n = r = null;
				}
			};
			e.scope.on();
			let c = e.effect = new dt(s);
			e.scope.off();
			let l = e.update = c.run.bind(c), u = e.job = c.runIfDirty.bind(c);
			u.i = e, u.id = e.uid, c.scheduler = () => ss(u), lp(e, !0), l();
		}, N = (e, t, n) => {
			t.component = e;
			let r = e.vnode.props;
			e.vnode = t, e.next = null, function(e, t, n, r) {
				let { props: i, attrs: a, vnode: { patchFlag: o } } = e, s = /* @__PURE__ */ R(i), [c] = e.propsOptions, l = !1;
				if ((r || o > 0) && !(o & 16)) {
					if (o & 8) {
						let n = e.vnode.dynamicProps;
						for (let r = 0; r < n.length; r++) {
							let o = n[r];
							if (_d(e.emitsOptions, o)) continue;
							let d = t[o];
							if (c) {
								if (u(a, o)) d !== a[o] && (a[o] = d, l = !0);
								else {
									let t = E(o), n = pf(c, s, t, d, e, !1);
									k(n, s[t]) && (i[t] = n);
								}
							} else d !== a[o] && (a[o] = d, l = !0);
						}
					}
				} else {
					ff(e, t, i, a) && (l = !0);
					let r;
					for (let a in s) t && (u(t, a) || (r = D(a)) !== a && u(t, r)) || (c ? n && (n[a] !== void 0 || n[r] !== void 0) && (i[a] = pf(c, s, a, void 0, e, !0)) : delete i[a]);
					if (a !== s) for (let e in a) t && u(t, e) || (delete a[e], l = !0);
				}
				l && rr(e.attrs, "set", "");
			}(e, t.props, r, n), op(e, t.children, n), un(), ls(e), dn();
		}, pe = (e, t, n, r, i, a, o, s, c = !1) => {
			let l = e && e.children, u = e ? e.shapeFlag : 0, d = t.children, { patchFlag: p, shapeFlag: m } = t;
			if (p > 0) {
				if (p & 128) {
					he(l, d, n, r, i, a, o, s, c);
					return;
				}
				if (p & 256) {
					me(l, d, n, r, i, a, o, s, c);
					return;
				}
			}
			m & 8 ? (u & 16 && rt(l, i, a), d !== l && f(n, d)) : u & 16 ? m & 16 ? he(l, d, n, r, i, a, o, s, c) : rt(l, i, a, !0) : (u & 8 && f(n, ""), m & 16 && O(d, n, r, i, a, o, s, c));
		}, me = (e, t, n, r, i, a, o, s, c) => {
			e ||= se, t ||= se;
			let l = e.length, u = t.length, d = Math.min(l, u), f = 0;
			for (; f < d; f++) {
				let r = t[f] = c ? eh(t[f]) : _m(t[f]);
				y(e[f], r, n, null, i, a, o, s, c);
			}
			l > u ? rt(e, i, a, !0, !1, d) : O(t, n, r, i, a, o, s, c, d);
		}, he = (e, t, n, r, i, a, o, s, c) => {
			let l = 0, u = t.length, d = e.length - 1, f = u - 1;
			for (; l <= d && l <= f;) {
				let r = e[l], u = t[l] = c ? eh(t[l]) : _m(t[l]);
				if (lm(r, u)) y(r, u, n, null, i, a, o, s, c);
				else break;
				l++;
			}
			for (; l <= d && l <= f;) {
				let r = e[d], l = t[f] = c ? eh(t[f]) : _m(t[f]);
				if (lm(r, l)) y(r, l, n, null, i, a, o, s, c);
				else break;
				d--, f--;
			}
			if (l > d) {
				if (l <= f) {
					let e = f + 1, d = e < u ? t[e].el : r;
					for (; l <= f;) y(null, t[l] = c ? eh(t[l]) : _m(t[l]), n, d, i, a, o, s, c), l++;
				}
			} else if (l > f) for (; l <= d;) _e(e[l], i, a, !0), l++;
			else {
				let p = l, m = l, h = /* @__PURE__ */ new Map();
				for (l = m; l <= f; l++) {
					let e = t[l] = c ? eh(t[l]) : _m(t[l]);
					e.key != null && h.set(e.key, l);
				}
				let g, _ = 0, v = f - m + 1, b = !1, x = 0, ee = Array(v);
				for (l = 0; l < v; l++) ee[l] = 0;
				for (l = p; l <= d; l++) {
					let r = e[l], u;
					if (_ >= v) _e(r, i, a, !0);
					else {
						if (r.key != null) u = h.get(r.key);
						else for (g = m; g <= f; g++) if (ee[g - m] === 0 && lm(r, t[g])) {
							u = g;
							break;
						}
						u === void 0 ? _e(r, i, a, !0) : (ee[u - m] = l + 1, u >= x ? x = u : b = !0, y(r, t[u], n, null, i, a, o, s, c), _++);
					}
				}
				let S = b ? function(e) {
					let t = e.slice(), n = [0], r, i, a, o, s, c = e.length;
					for (r = 0; r < c; r++) {
						let c = e[r];
						if (c !== 0) {
							if (i = n[n.length - 1], e[i] < c) {
								t[r] = i, n.push(r);
								continue;
							}
							for (a = 0, o = n.length - 1; a < o;) s = a + o >> 1, e[n[s]] < c ? a = s + 1 : o = s;
							c < e[n[a]] && (a > 0 && (t[r] = n[a - 1]), n[a] = r);
						}
					}
					for (a = n.length, o = n[a - 1]; a-- > 0;) n[a] = o, o = t[o];
					return n;
				}(ee) : se;
				for (g = S.length - 1, l = v - 1; l >= 0; l--) {
					let e = m + l, d = t[e], f = t[e + 1], p = e + 1 < u ? f.el || pp(f) : r;
					ee[l] === 0 ? y(null, d, n, p, i, a, o, s, c) : b && (g < 0 || l !== S[g] ? ge(d, n, p, 2) : g--);
				}
			}
		}, ge = (e, t, n, a, o = null) => {
			let { el: s, type: c, transition: l, children: u, shapeFlag: d } = e;
			if (d & 6) ge(e.component.subTree, t, n, a);
			else if (d & 128) e.suspense.move(t, n, a);
			else if (d & 64) c.move(e, t, n, ot);
			else if (c === G) {
				r(s, t, n);
				for (let e = 0; e < u.length; e++) ge(u[e], t, n, a);
				r(e.anchor, t, n);
			} else if (c === _p) S(e, t, n);
			else if (a !== 2 && d & 1 && l) {
				if (a === 0) l.persisted && !s[dc] ? r(s, t, n) : (l.beforeEnter(s), r(s, t, n), W(() => l.enter(s), o));
				else {
					let { leave: a, delayLeave: o } = l, c = () => {
						e.ctx.isUnmounted ? i(s) : r(s, t, n);
					}, u = () => {
						c();
						let { afterLeave: e } = l;
						e && e();
					}, d = () => {
						let e = s._isLeaving || !!s[dc];
						s._isLeaving && s[dc](!0), l.persisted && !e ? u() : a(s, u);
					};
					o ? o(s, c, d) : d();
				}
			} else r(s, t, n);
		}, _e = (e, t, n, r = !1, i = !1) => {
			let { type: a, props: o, ref: s, children: c, dynamicChildren: l, shapeFlag: u, patchFlag: d, dirs: f, cacheIndex: p, memo: m } = e;
			if ((d === -2 || l && l.hasOnce) && (i = !1), s != null && (un(), tl(s, null, n, e, !0), dn()), p == null || e.ctx && e.ctx !== t || (t.renderCache[p] = void 0), u & 256 && t.ctx.deactivate(e)) return;
			let h = u & 1 && f, g = !il(e), _;
			if (g && (_ = o && o.onVnodeBeforeUnmount) && rh(_, t, e), u & 6) nt(e.component, n, r);
			else {
				if (u & 128) {
					e.suspense.unmount(n, r);
					return;
				}
				h && ec(e, null, t, "beforeUnmount"), u & 64 ? e.type.remove(e, t, n, ot, r) : l && !l.hasOnce && (a !== G || d > 0 && d & 64) ? rt(l, t, n, !1, !0) : (a === G && d & 384 || !i && u & 16) && rt(c, t, n), r && et(e);
			}
			let v = m != null && p == null;
			(g && (_ = o && o.onVnodeUnmounted) || h || v) && W(() => {
				_ && rh(_, t, e), h && ec(e, null, t, "unmounted"), v && (e.el = null);
			}, n);
		}, et = (e) => {
			let { type: t, el: n, anchor: r, transition: a } = e, o = t === G;
			if (o && !a) {
				tt(n, r);
				return;
			}
			if (t === _p) {
				C(e), a && a.afterLeave && a.afterLeave();
				return;
			}
			let s = o ? mc(e) : e, c = () => {
				o ? p(n) && tt(n, r) : i(n), a && a.afterLeave && a.afterLeave();
			};
			if (s && s.shapeFlag & 1 && a && !a.persisted) {
				let { leave: e, delayLeave: t } = a, n = s.el, r = () => e(n, c);
				t ? t(n, c, r) : r();
			} else c();
		}, tt = (e, t) => {
			let n;
			for (; e !== t;) n = m(e), i(e), e = n;
			i(t);
		}, nt = (e, t, n) => {
			let { bum: r, scope: i, job: a, subTree: o, um: s, m: c, a: l } = e;
			fp(c), fp(l), r && ae(r), i.stop(), a ? (a.flags |= 8, _e(o, e, t, n)) : o && (o.transition = e.vnode.transition, _e(o, e, t, n)), s && W(s, t);
			let u = () => {
				e.isUnmounted = !0;
			};
			u.flags = 16, W(u, t);
		}, rt = (e, t, n, r = !1, i = !1, a = 0) => {
			for (let o = a; o < e.length; o++) _e(e[o], t, n, r, i);
		}, it = (e) => {
			if (e.shapeFlag & 6) return it(e.component.subTree);
			if (e.shapeFlag & 128) return e.suspense.next();
			let t = m(e.anchor || e.el);
			for (; t && t[lc];) t = m(t[lc]);
			return t;
		}, at = (e, t, n) => {
			(function(e, t) {
				if (ds) {
					e();
					return;
				}
				let n = t === void 0 ? void 0 : new Set(es);
				e(), ds = !0;
				try {
					ls(void 0, t), us(void 0, n, t);
				} finally {
					ds = !1;
				}
			})(() => {
				e == null ? t._vnode && _e(t._vnode, null, null, !0) : y(t._vnode || null, e, t, null, null, null, n), t._vnode = e;
			}, e && t._vnode ? void 0 : e && e.component ? e.component.uid : ah);
		}, ot = {
			p: y,
			um: _e,
			m: ge,
			r: et,
			mt: M,
			mc: O,
			pc: pe,
			pbc: A,
			n: it,
			o: e
		}, P, ct;
		return {
			render: at,
			hydrate: P,
			createApp: function(e, t) {
				return function(t, n = null) {
					h(t) || (t = s({}, t)), n != null && !v(n) && (n = null);
					let r = ld(), i = /* @__PURE__ */ new WeakSet(), a = [], o = !1, c = r.app = {
						_uid: ud++,
						_component: t,
						_props: n,
						_container: null,
						_context: r,
						_instance: null,
						version: rg,
						get config() {
							return r.config;
						},
						set config(e) {},
						use(e, ...t) {
							return i.has(e) || (e && h(e.install) ? (i.add(e), e.install(c, ...t)) : h(e) && (i.add(e), e(c, ...t))), c;
						},
						mixin(e) {
							return r.mixins.includes(e) || r.mixins.push(e), c;
						},
						component(e, t) {
							return t ? (r.components[e] = t, c) : r.components[e];
						},
						directive(e, t) {
							return t ? (r.directives[e] = t, c) : r.directives[e];
						},
						mount(i, a, s) {
							if (!o) {
								let a = c._ceVNode || J(t, n);
								return a.appContext = r, s === !0 ? s = "svg" : s === !1 && (s = void 0), e(a, i, s), o = !0, c._container = i, i.__vue_app__ = c, eg(a.component);
							}
						},
						onUnmount(e) {
							a.push(e);
						},
						unmount() {
							o && (mo(a, c._instance, 16), e(null, c._container), delete c._container.__vue_app__);
						},
						provide(e, t) {
							return r.provides[e] = t, c;
						},
						runWithContext(e) {
							let t = dd;
							dd = c;
							try {
								return e();
							} finally {
								dd = t;
							}
						}
					};
					return c;
				};
			}(at, P)
		};
	}(e);
}
function cp({ type: e, props: t }, n) {
	return n === "svg" && e === "foreignObject" || n === "mathml" && e === "annotation-xml" && t && t.encoding && t.encoding.includes("html") ? void 0 : n;
}
function lp({ effect: e, job: t }, n) {
	n ? (e.flags |= 32, t.flags |= 4) : (e.flags &= -33, t.flags &= -5);
}
function up(e, t, n = !1) {
	let r = e.children, i = t.children;
	if (d(r) && d(i)) for (let e = 0; e < r.length; e++) {
		let t = r[e], a = i[e];
		a.shapeFlag & 1 && !a.dynamicChildren && ((a.patchFlag <= 0 || a.patchFlag === 32) && (a = i[e] = eh(i[e]), a.el = t.el), !n && a.patchFlag !== -2 && up(t, a)), a.type === gp && (a.patchFlag === -1 && (a = i[e] = eh(a)), a.el = t.el), a.type === _p && (a = i[e] = eh(a), a.el = t.el, a.anchor = t.anchor), a.type === K && !a.el && (a.el = t.el);
	}
}
function dp(e) {
	let t = e.subTree.component;
	if (t) return t.asyncDep && !t.asyncResolved ? t : dp(t);
}
function fp(e) {
	if (e) for (let t = 0; t < e.length; t++) e[t].flags |= 8;
}
function pp(e) {
	if (e.placeholder) return e.placeholder;
	let t = e.component;
	if (t) return pp(t.subTree);
	let n = e.suspense;
	return n && n.activeBranch ? pp(n.activeBranch) : null;
}
var mp = (e) => e.__isSuspense, hp = /* @__PURE__ */ Symbol("_deferredEnter"), G = /* @__PURE__ */ Symbol.for("v-fgt"), gp = /* @__PURE__ */ Symbol.for("v-txt"), K = /* @__PURE__ */ Symbol.for("v-cmt"), _p = /* @__PURE__ */ Symbol.for("v-stc"), em = [], q = null;
function tm(e = !1) {
	em.push(q = e ? null : []);
}
function nm() {
	em.pop(), q = em[em.length - 1] || null;
}
var rm = 1;
function im(e, t = !1) {
	rm += e, e < 0 && q && t && (q.hasOnce = !0);
}
function am(e) {
	return e.dynamicChildren = rm > 0 ? q || se : null, nm(), rm > 0 && q && q.push(e), e;
}
function om(e, t, n, r, i, a) {
	return am(fm(e, t, n, r, i, a, !0));
}
function sm(e, t, n, r, i) {
	return am(J(e, t, n, r, i, !0));
}
function cm(e) {
	return e ? e.__v_isVNode === !0 : !1;
}
function lm(e, t) {
	return e.type === t.type && e.key === t.key;
}
var um = ({ key: e }) => e ?? null, dm = (e) => {
	let t = e.ref;
	return typeof t == "number" && (t = "" + t), g(t) || /* @__PURE__ */ B(t) || h(t) ? {
		i: H,
		r: t,
		k: e.ref_key,
		f: !!e.ref_for
	} : t;
};
function fm(e, t = null, n = null, r = 0, i = null, a = e === G ? 0 : 1, o = !1, s = !1) {
	let c = {
		__v_isVNode: !0,
		__v_skip: !0,
		type: e,
		props: t,
		key: t && um(t),
		ref: t && t.ref != null ? dm(t) : null,
		scopeId: ms,
		slotScopeIds: null,
		children: n,
		component: null,
		suspense: null,
		ssContent: null,
		ssFallback: null,
		dirs: null,
		transition: null,
		el: null,
		anchor: null,
		target: null,
		targetStart: null,
		targetAnchor: null,
		staticCount: 0,
		shapeFlag: a,
		patchFlag: r,
		dynamicProps: i,
		dynamicChildren: null,
		appContext: null,
		ctx: H
	};
	return s ? (th(c, n), a & 128 && e.normalize(c)) : n && (c.shapeFlag |= g(n) ? 8 : 16), rm > 0 && !o && q && (c.patchFlag > 0 || a & 6) && c.patchFlag !== 32 && q.push(c), c;
}
var J = function(e, t = null, n = null, r = 0, i = null, a = !1) {
	var o;
	if (e && e !== ou || (e = K), cm(e)) {
		let r = pm(e, t, !0);
		if (n && th(r, n), rm > 0 && !a && q) {
			let t = r.shapeFlag & 6 ? q.indexOf(e) : -1;
			t > -1 ? q[t] = r : q.push(r);
		}
		return r.patchFlag = -2, r;
	}
	if (o = e, h(o) && "__vccOpts" in o && (e = e.__vccOpts), t) {
		t = function(e) {
			return e ? /* @__PURE__ */ aa(e) ? s({}, e) : uf(e) ? s({}, e[gh] || e) : e : null;
		}(t);
		let { class: e, style: n } = t;
		e && !g(e) && (t.class = N(e)), v(n) && (/* @__PURE__ */ aa(n) && !d(n) && (n = s({}, n)), t.style = j(n));
	}
	let c = g(e) ? 1 : mp(e) ? 128 : uc(e) ? 64 : v(e) ? 4 : h(e) ? 2 : 0;
	return fm(e, t, n, r, i, c, a, !0);
};
function pm(e, t, n = !1, r = !1) {
	let { props: i, ref: a, patchFlag: o, children: s, transition: c } = e, l = t ? nh(i || {}, t) : i, u = {
		__v_isVNode: !0,
		__v_skip: !0,
		type: e.type,
		props: l,
		key: l && um(l),
		ref: t && t.ref ? n && a ? d(a) ? a.concat(dm(t)) : [a, dm(t)] : dm(t) : a,
		scopeId: e.scopeId,
		slotScopeIds: e.slotScopeIds,
		children: s,
		component: e.component,
		suspense: e.suspense,
		ssContent: e.ssContent && pm(e.ssContent),
		ssFallback: e.ssFallback && pm(e.ssFallback),
		dirs: e.dirs,
		transition: c,
		el: e.el,
		anchor: e.anchor,
		target: e.target,
		targetStart: e.targetStart,
		targetAnchor: e.targetAnchor,
		staticCount: e.staticCount,
		shapeFlag: e.shapeFlag,
		patchFlag: t && e.type !== G ? o === -1 ? 16 : o | 16 : o,
		dynamicProps: e.dynamicProps,
		dynamicChildren: e.dynamicChildren,
		appContext: e.appContext,
		ctx: e.ctx
	};
	return e.placeholder && (u.placeholder = e.placeholder), e.ce && (u.ce = e.ce), e.cacheIndex != null && (u.cacheIndex = e.cacheIndex), c && r && pc(u, c.clone(u)), u;
}
function mm(e = " ", t = 0) {
	return J(gp, null, e, t);
}
function hm(e, t) {
	let n = J(_p, null, e);
	return n.staticCount = t, n;
}
function gm(e = "", t = !1) {
	return t ? (tm(), sm(K, null, e)) : J(K, null, e);
}
function _m(e) {
	return e == null || typeof e == "boolean" ? J(K) : d(e) ? J(G, null, e.slice()) : cm(e) ? eh(e) : J(gp, null, String(e));
}
function eh(e) {
	return e.el === null && e.patchFlag !== -1 || e.memo ? e : pm(e);
}
function th(e, t) {
	let n = 0, { shapeFlag: r } = e;
	if (t == null) t = null;
	else if (d(t)) n = 16;
	else if (typeof t == "object") {
		if (r & 65) {
			let n = t.default;
			n && (n._c && (n._d = !1), th(e, n()), n._c && (n._d = !0));
			return;
		}
		{
			n = 32;
			let r = t._;
			!r && !uf(t) ? t._ctx = H : r === 3 && H && (H.slots._ === 1 ? t._ = 1 : (t._ = 2, e.patchFlag |= 1024));
		}
	} else if (h(t)) {
		if (r & 65) {
			th(e, { default: t });
			return;
		}
		t = {
			default: t,
			_ctx: H
		}, n = 32;
	} else t = String(t), r & 64 ? (n = 16, t = [mm(t)]) : n = 8;
	e.children = t, e.shapeFlag |= n;
}
function nh(...e) {
	let t = {};
	for (let n = 0; n < e.length; n++) {
		let r = e[n];
		for (let e in r) if (e === "class") {
			if (t.class !== r.class) {
				let e = N(r.class);
				t.class ? e && (t.class += " " + e) : t.class = e;
			}
		} else if (e === "style") t.style = j([t.style, r.style]);
		else if (a(e)) {
			let n = t[e], i = r[e];
			i && n !== i && !(d(n) && n.includes(i)) ? t[e] = n ? [].concat(n, i) : i : i == null && n == null && !o(e) && (t[e] = i);
		} else e !== "" && (t[e] = r[e]);
	}
	return t;
}
function rh(e, t, n, r = null) {
	mo(e, t, 7, [n, r]);
}
var ih = /* @__PURE__ */ ld(), ah = 0, Y = null, oh = () => Y || H, sh, ch;
{
	let e = le(), t = (t, n) => {
		let r;
		return (r = e[t]) || (r = e[t] = []), r.push(n), (e) => {
			r.length > 1 ? r.forEach((t) => t(e)) : r[0](e);
		};
	};
	sh = t("__VUE_INSTANCE_SETTERS__", (e) => Y = e), ch = t("__VUE_SSR_SETTERS__", (e) => fh = e);
}
var lh = (e) => {
	let t = Y;
	return sh(e), e.scope.on(), () => {
		e.scope.off(), sh(t);
	};
}, uh = () => {
	Y && Y.scope.off(), sh(null);
};
function dh(e) {
	return e.vnode.shapeFlag & 4;
}
var fh = !1;
function ph(e, t = !1, n = !1) {
	t && ch(t);
	let { props: r, children: i } = e.vnode, a = dh(e);
	df(e, r, a, t), ap(e, i, n || t);
	let o = a ? function(e, t) {
		let n = e.type;
		e.accessCache = /* @__PURE__ */ Object.create(null), e.proxy = new Proxy(e.ctx, pu);
		let { setup: r } = n;
		if (r) {
			un();
			let n = e.setupContext = r.length > 1 ? function(e) {
				return {
					attrs: new Proxy(e.attrs, _h),
					slots: e.slots,
					emit: e.emit,
					expose: (t) => {
						e.exposed = t || {};
					}
				};
			}(e) : null, i = lh(e), a = po(r, e, 0, [e.props, n]), o = y(a);
			if (dn(), i(), (o || e.sp) && !il(e) && gc(e), o) {
				if (a.then(uh, uh), t) return a.then((n) => {
					ch(!0);
					try {
						mh(e, n, t);
					} finally {
						ch(!1);
					}
				}).catch((t) => {
					ho(t, e, 0, void 0, !0), e.ssrRender = (e, t) => t("<!---->");
				});
				e.asyncDep = a;
			} else mh(e, a, t);
		} else hh(e, t);
	}(e, t) : void 0;
	return t && ch(!1), o;
}
function mh(e, t, n) {
	h(t) ? e.type.__ssrInlineRender ? e.ssrRender = t : e.render = t : v(t) && (e.setupState = ha(t)), hh(e, n);
}
function hh(e, t, n) {
	let r = e.type;
	e.render ||= r.render || fe;
	{
		let t = lh(e);
		un();
		try {
			gu(e);
		} finally {
			dn(), t();
		}
	}
}
var gh = /* @__PURE__ */ Symbol(), _h = { get(e, t) {
	return I(e, "get", ""), t === gh ? e : e[t];
} };
function eg(e) {
	var t;
	return e.exposed ? e.exposeProxy ||= new Proxy(ha((t = e.exposed, !u(t, "__v_skip") && Object.isExtensible(t) && A(t, "__v_skip", !0), t)), {
		get(t, n) {
			if (n in t) return t[n];
			if (n in du) return du[n](e);
		},
		has(e, t) {
			return t in e || t in du;
		}
	}) : e.proxy;
}
var tg = (e, t) => /* @__PURE__ */ ao(e, t, fh);
function ng(e, t, n) {
	try {
		im(-1);
		let r = arguments.length;
		return r === 2 ? v(t) && !d(t) ? cm(t) ? J(e, null, [t]) : J(e, t) : J(e, null, t) : (r > 3 ? n = Array.prototype.slice.call(arguments, 2) : r === 3 && cm(n) && (n = [n]), J(e, t, n));
	} finally {
		im(1);
	}
}
var rg = "3.5.49";
// node_modules/clsx/dist/clsx.mjs
function ig(e) {
	var t, n, r = "";
	if (typeof e == "string" || typeof e == "number") r += e;
	else if (typeof e == "object") {
		if (Array.isArray(e)) {
			var i = e.length;
			for (t = 0; t < i; t++) e[t] && (n = ig(e[t])) && (r && (r += " "), r += n);
		} else for (n in e) e[n] && (r && (r += " "), r += n);
	}
	return r;
}
function ag() {
	for (var e, t, n = 0, r = "", i = arguments.length; n < i; n++) (e = arguments[n]) && (t = ig(e)) && (r && (r += " "), r += t);
	return r;
}
// node_modules/class-variance-authority/dist/index.mjs
var og = (e) => typeof e == "boolean" ? `${e}` : e === 0 ? "0" : e, sg = ag, cg = (e, t) => (n) => {
	if (t?.variants == null) return sg(e, n?.class, n?.className);
	let { variants: r, defaultVariants: i } = t, a = Object.keys(r).map((e) => {
		let t = n?.[e], a = i?.[e];
		if (t === null) return null;
		let o = og(t) || og(a);
		return r[e][o];
	}), o = n && Object.entries(n).reduce((e, t) => {
		let [n, r] = t;
		return r === void 0 || (e[n] = r), e;
	}, {});
	return sg(e, a, t?.compoundVariants?.reduce((e, t) => {
		let { class: n, className: r, ...a } = t;
		return Object.entries(a).every((e) => {
			let [t, n] = e;
			return Array.isArray(n) ? n.includes({
				...i,
				...o
			}[t]) : {
				...i,
				...o
			}[t] === n;
		}) ? [
			...e,
			n,
			r
		] : e;
	}, []), n?.class, n?.className);
}, 
// src/components/ui/button.variants.ts
lg = cg("inline-flex items-center justify-center rounded-md text-base font-medium ring-offset-background transition-colors focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 cursor-pointer select-none", {
	variants: {
		variant: {
			primary: "bg-primary text-primary-foreground hover:bg-primary/90",
			destructive: "bg-destructive text-destructive-foreground hover:bg-destructive/90",
			outline: "border border-input bg-background hover:bg-accent hover:text-accent-foreground",
			secondary: "bg-secondary text-secondary-foreground hover:bg-secondary/80",
			ghost: "hover:bg-accent hover:text-accent-foreground"
		},
		size: {
			sm: "rounded-md px-3 py-1",
			md: "h-10 px-4 py-2",
			lg: "h-11 rounded-md px-8"
		}
	},
	defaultVariants: {
		variant: "primary",
		size: "md"
	}
}), 
// node_modules/tailwind-merge/dist/bundle-mjs.mjs
ug = (e, t) => {
	let n = Array(e.length + t.length);
	for (let t = 0; t < e.length; t++) n[t] = e[t];
	for (let r = 0; r < t.length; r++) n[e.length + r] = t[r];
	return n;
}, dg = (e = /* @__PURE__ */ new Map(), t = null, n) => ({
	nextPart: e,
	validators: t,
	classGroupId: n
}), fg = "-", pg = [], mg = "arbitrary..", hg = (e) => {
	let t = e_(e), { conflictingClassGroups: n, conflictingClassGroupModifiers: r } = e;
	return {
		getClassGroupId: (e) => {
			if (e.startsWith("[") && e.endsWith("]")) return _g(e);
			let n = e.split(fg);
			return gg(n, +(n[0] === "" && n.length > 1), t);
		},
		getConflictingClassGroupIds: (e, t) => {
			if (t) {
				let t = r[e], i = n[e];
				return t ? i ? ug(i, t) : t : i || pg;
			}
			return n[e] || pg;
		}
	};
}, gg = (e, t, n) => {
	if (e.length - t === 0) return n.classGroupId;
	let r = e[t], i = n.nextPart.get(r);
	if (i) {
		let n = gg(e, t + 1, i);
		if (n) return n;
	}
	let a = n.validators;
	if (a === null) return;
	let o = t === 0 ? e.join(fg) : e.slice(t).join(fg), s = a.length;
	for (let e = 0; e < s; e++) {
		let t = a[e];
		if (t.validator(o)) return t.classGroupId;
	}
}, _g = (e) => e.slice(1, -1).indexOf(":") === -1 ? void 0 : (() => {
	let t = e.slice(1, -1), n = t.indexOf(":"), r = t.slice(0, n);
	return r ? mg + r : void 0;
})(), e_ = (e) => {
	let { theme: t, classGroups: n } = e;
	return t_(n, t);
}, t_ = (e, t) => {
	let n = dg();
	for (let r in e) n_(e[r], n, r, t);
	return n;
}, n_ = (e, t, n, r) => {
	let i = e.length;
	for (let a = 0; a < i; a++) r_(e[a], t, n, r);
}, r_ = (e, t, n, r) => {
	typeof e == "string" ? i_(e, t, n) : typeof e == "function" ? a_(e, t, n, r) : o_(e, t, n, r);
}, i_ = (e, t, n) => {
	let r = e === "" ? t : s_(t, e);
	r.classGroupId = n;
}, a_ = (e, t, n, r) => {
	c_(e) ? n_(e(r), t, n, r) : (t.validators === null && (t.validators = []), t.validators.push({
		classGroupId: n,
		validator: e
	}));
}, o_ = (e, t, n, r) => {
	let i = Object.entries(e), a = i.length;
	for (let e = 0; e < a; e++) {
		let [a, o] = i[e];
		n_(o, s_(t, a), n, r);
	}
}, s_ = (e, t) => {
	let n = e, r = t.split(fg), i = r.length;
	for (let e = 0; e < i; e++) {
		let t = r[e], i = n.nextPart.get(t);
		i || (i = dg(), n.nextPart.set(t, i)), n = i;
	}
	return n;
}, c_ = (e) => "isThemeGetter" in e && e.isThemeGetter === !0, l_ = (e) => {
	if (e < 1) return {
		get: () => void 0,
		set: () => {}
	};
	let t = 0, n = Object.create(null), r = Object.create(null), i = (i, a) => {
		n[i] = a, ++t > e && (t = 0, r = n, n = Object.create(null));
	};
	return {
		get(e) {
			let t = n[e];
			if (t !== void 0) return t;
			if ((t = r[e]) !== void 0) return i(e, t), t;
		},
		set(e, t) {
			e in n ? n[e] = t : i(e, t);
		}
	};
}, u_ = "!", d_ = ":", f_ = [], p_ = (e, t, n, r, i) => ({
	modifiers: e,
	hasImportantModifier: t,
	baseClassName: n,
	maybePostfixModifierPosition: r,
	isExternal: i
}), m_ = (e) => {
	let { prefix: t, experimentalParseClassName: n } = e, r = (e) => {
		let t = [], n = 0, r = 0, i = 0, a, o = e.length;
		for (let s = 0; s < o; s++) {
			let c = e[s];
			if (n === 0 && r === 0) {
				if (c === d_) {
					t.push(e.slice(i, s)), i = s + 1;
					continue;
				}
				if (c === "/") {
					a = s;
					continue;
				}
			}
			if (c === "[") n++;
			else if (c === "]") n--;
			else if (c === "(") r++;
			else if (c === ")") r--;
			else if (c === "\\") s++;
			else if (c === "\"" || c === "'") for (; ++s < o;) {
				let t = e[s];
				if (t === "\\") s++;
				else if (t === c) break;
			}
		}
		let s = t.length === 0 ? e : e.slice(i), c = s, l = !1;
		s.endsWith(u_) ? (c = s.slice(0, -1), l = !0) : s.startsWith(u_) && (c = s.slice(1), l = !0);
		let u = l && s.startsWith(u_) ? 1 : 0, d = a && a > i ? a - i - u : void 0;
		return p_(t, l, c, d);
	};
	if (t) {
		let e = t + d_, n = r;
		r = (t) => t.startsWith(e) ? n(t.slice(e.length)) : p_(f_, !1, t, void 0, !0);
	}
	if (n) {
		let e = r;
		r = (t) => n({
			className: t,
			parseClassName: e
		});
	}
	return r;
}, h_ = (e) => {
	let t = /* @__PURE__ */ new Map();
	return e.orderSensitiveModifiers.forEach((e, n) => {
		t.set(e, 1e6 + n);
	}), (e) => {
		let n = [], r = [];
		for (let i = 0; i < e.length; i++) {
			let a = e[i], o = a[0] === "[", s = t.has(a);
			o || s ? (r.length > 0 && (r.sort(), n.push(...r), r = []), n.push(a)) : r.push(a);
		}
		return r.length > 0 && (r.sort(), n.push(...r)), n;
	};
}, g_ = (e) => {
	let t = Object.create(null), n = e.postfixLookupClassGroups;
	if (n) for (let e = 0; e < n.length; e++) t[n[e]] = !0;
	return t;
}, __ = /\s+/, e1 = (e, t) => {
	let { parseClassName: n, getClassGroupId: r, getConflictingClassGroupIds: i, sortModifiers: a, postfixLookupClassGroupIds: o } = t, s = [], c = e.trim().split(__), l = "";
	for (let e = c.length - 1; e >= 0; --e) {
		let t = c[e], { isExternal: u, modifiers: d, hasImportantModifier: f, baseClassName: p, maybePostfixModifierPosition: m } = n(t);
		if (u) {
			l = t + (l.length > 0 ? " " + l : l);
			continue;
		}
		let h = !!m, g;
		if (h) {
			g = r(p.substring(0, m));
			let e = g && o[g] ? r(p) : void 0;
			e && e !== g && (g = e, h = !1);
		} else g = r(p);
		if (!g) {
			if (!h || !(g = r(p))) {
				l = t + (l.length > 0 ? " " + l : l);
				continue;
			}
			h = !1;
		}
		let _ = d.length === 0 ? "" : d.length === 1 ? d[0] : a(d).join(":"), v = f ? _ + u_ : _, y = v + g;
		if (s.indexOf(y) > -1) continue;
		s.push(y);
		let b = i(g, h);
		for (let e = 0; e < b.length; ++e) {
			let t = b[e];
			s.push(v + t);
		}
		l = t + (l.length > 0 ? " " + l : l);
	}
	return l;
}, t1 = (...e) => {
	let t = 0, n, r, i = "";
	for (; t < e.length;) (n = e[t++]) && (r = n1(n)) && (i && (i += " "), i += r);
	return i;
}, n1 = (e) => {
	if (typeof e == "string") return e;
	let t, n = "";
	for (let r = 0; r < e.length; r++) e[r] && (t = n1(e[r])) && (n && (n += " "), n += t);
	return n;
}, r1 = (e, ...t) => {
	let n, r, i, a, o = (o) => (n = ((e) => ({
		cache: l_(e.cacheSize),
		parseClassName: m_(e),
		sortModifiers: h_(e),
		postfixLookupClassGroupIds: g_(e),
		...hg(e)
	}))(t.reduce((e, t) => t(e), e())), r = n.cache.get, i = n.cache.set, a = s, s(o)), s = (e) => {
		let t = r(e);
		if (t) return t;
		let a = e1(e, n);
		return i(e, a), a;
	};
	return a = o, (...e) => a(t1(...e));
}, i1 = [], X = (e) => {
	let t = (t) => t[e] || i1;
	return t.isThemeGetter = !0, t.themeKey = e, t;
}, a1 = /^\[(?:(\w[\w-]*):)?(.+)\]$/i, o1 = /^\((?:(\w[\w-]*):)?(.+)\)$/i, s1 = /^\d+(?:\.\d+)?\/\d+(?:\.\d+)?$/, c1 = /^(\d+(\.\d+)?)?(xs|sm|md|lg|xl)$/, l1 = /\d+(%|px|r?em|[sdl]?v([hwib]|min|max)|pt|pc|in|cm|mm|Q|cap|ch|ex|r?lh|cq(w|h|i|b|min|max))|\b(calc|min|max|clamp)\(.+\)|^--spacing\(.+\)|^0$/, u1 = /^[+-]?(?:\d*\.)?\d+(?:[eE][+-]?\d+)?(?:r?ic|r(?:cap|ch|ex))$/, d1 = /^(rgba?|hsla?|hwb|(ok)?(lab|lch)|color-mix|color|light-dark|contrast-color|device-cmyk|--alpha)\(.+\)$/i, f1 = /^(?:_*[+-]?(?:\d|\.\d)|[\w-]+\(|_*(?:inherit|initial|revert(?:-layer)?|unset)_*$)/i, p1 = /^(inset_)?-?((\d+)?\.?(\d+)[a-z]+|0)_-?((\d+)?\.?(\d+)[a-z]+|0)/, m1 = /^(url|image|image-set|cross-fade|element|(repeating-)?(linear|radial|conic)-gradient)\(.+\)$/, h1 = (e) => s1.test(e), Z = (e) => !!e && !Number.isNaN(Number(e)), g1 = (e) => !!e && Number.isInteger(Number(e)), _1 = (e) => e.endsWith("%") && Z(e.slice(0, -1)), e0 = (e) => c1.test(e), t0 = () => !0, n0 = (e) => (l1.test(e) || u1.test(e)) && !d1.test(e), r0 = (e) => f1.test(e) && !d1.test(e), i0 = () => !1, a0 = (e) => p1.test(e), o0 = (e) => m1.test(e), s0 = (e) => !Q(e) && !$(e), c0 = (e) => e.startsWith("@container") && (e[10] === "/" && e[11] !== void 0 || e[11] === "s" && e[16] !== void 0 && e.startsWith("-size/", 10) || e[11] === "n" && e[18] !== void 0 && e.startsWith("-normal/", 10)), l0 = (e) => cv(e, fv, i0), Q = (e) => a1.test(e), u0 = (e) => cv(e, pv, n0), d0 = (e) => cv(e, mv, r0), f0 = (e) => cv(e, hv, Z), p0 = (e) => cv(e, _v, t0), m0 = (e) => cv(e, gv, i0), h0 = (e) => cv(e, uv, i0), g0 = (e) => cv(e, dv, o0), _0 = (e) => cv(e, ey, a0), $ = (e) => o1.test(e), ev = (e) => lv(e, pv), tv = (e) => lv(e, mv, !0), nv = (e) => lv(e, gv), rv = (e) => lv(e, uv), iv = (e) => lv(e, fv), av = (e) => lv(e, dv), ov = (e) => lv(e, ey, !0), sv = (e) => lv(e, _v, !0), cv = (e, t, n) => {
	let r = a1.exec(e);
	return r ? r[1] ? t(r[1]) : n(r[2]) : !1;
}, lv = (e, t, n = !1) => {
	let r = o1.exec(e);
	return r ? r[1] ? t(r[1]) : n : !1;
}, uv = (e) => e === "position" || e === "percentage", dv = (e) => e === "image" || e === "url", fv = (e) => e === "length" || e === "size" || e === "bg-size", pv = (e) => e === "length", mv = (e) => e !== "color", hv = (e) => e === "number", gv = (e) => e === "family-name", _v = (e) => e === "number" || e === "weight", ey = (e) => e === "shadow", ty = /*#__PURE__*/ r1(() => {
	let e = X("color"), t = X("font"), n = X("text"), r = X("font-weight"), i = X("tracking"), a = X("leading"), o = X("breakpoint"), s = X("container"), c = X("spacing"), l = X("radius"), u = X("shadow"), d = X("inset-shadow"), f = X("text-shadow"), p = X("drop-shadow"), m = X("blur"), h = X("perspective"), g = X("aspect"), _ = X("ease"), v = X("animate"), y = () => [
		"auto",
		"avoid",
		"all",
		"avoid-page",
		"page",
		"left",
		"right",
		"column"
	], b = () => [
		"center",
		"top",
		"bottom",
		"left",
		"right",
		"top-left",
		"left-top",
		"top-right",
		"right-top",
		"bottom-right",
		"right-bottom",
		"bottom-left",
		"left-bottom"
	], x = () => [
		...b(),
		$,
		Q
	], ee = () => [
		"auto",
		"hidden",
		"clip",
		"visible",
		"scroll"
	], S = () => [
		"auto",
		"contain",
		"none"
	], C = () => [
		$,
		Q,
		c
	], w = () => [
		h1,
		"full",
		"auto",
		...C()
	], te = () => [
		g1,
		"none",
		"subgrid",
		$,
		Q
	], T = () => [
		"auto",
		{ span: [
			"full",
			g1,
			$,
			Q
		] },
		g1,
		$,
		Q
	], ne = () => [
		g1,
		"auto",
		$,
		Q
	], E = () => [
		"auto",
		"min",
		"max",
		"fr",
		Z,
		$,
		Q
	], re = () => [
		"start",
		"end",
		"center",
		"between",
		"around",
		"evenly",
		"stretch",
		"baseline",
		"center-safe",
		"end-safe"
	], D = () => [
		"start",
		"end",
		"center",
		"stretch",
		"center-safe",
		"end-safe"
	], O = () => ["auto", ...C()], ie = () => [
		h1,
		"auto",
		"full",
		"dvw",
		"dvh",
		"lvw",
		"lvh",
		"svw",
		"svh",
		"min",
		"max",
		"fit",
		...C()
	], k = () => [
		s,
		h1,
		"screen",
		"full",
		"dvw",
		"lvw",
		"svw",
		"min",
		"max",
		"fit",
		...C()
	], ae = () => [
		h1,
		"screen",
		"full",
		"lh",
		"dvh",
		"lvh",
		"svh",
		"min",
		"max",
		"fit",
		...C()
	], A = () => [
		e,
		$,
		Q
	], oe = () => [
		...b(),
		rv,
		h0,
		{ position: [$, Q] }
	], se = () => ["no-repeat", { repeat: [
		"",
		"x",
		"y",
		"space",
		"round"
	] }], ce = () => [
		"auto",
		"cover",
		"contain",
		iv,
		l0,
		{ size: [$, Q] }
	], le = () => [
		_1,
		ev,
		u0
	], j = () => [
		"",
		"none",
		"full",
		l,
		$,
		Q
	], M = () => [
		"",
		Z,
		ev,
		u0
	], ue = () => [
		"solid",
		"dashed",
		"dotted",
		"double"
	], de = () => [
		"normal",
		"multiply",
		"screen",
		"overlay",
		"darken",
		"lighten",
		"color-dodge",
		"color-burn",
		"hard-light",
		"soft-light",
		"difference",
		"exclusion",
		"hue",
		"saturation",
		"color",
		"luminosity"
	], N = () => [
		Z,
		_1,
		tv,
		d0
	], fe = () => [
		"",
		"none",
		m,
		$,
		Q
	], pe = () => [
		"none",
		Z,
		$,
		Q
	], me = () => [
		"none",
		Z,
		$,
		Q
	], he = () => [
		Z,
		$,
		Q
	], ge = () => [
		h1,
		"full",
		...C()
	];
	return {
		cacheSize: 500,
		theme: {
			animate: [
				"spin",
				"ping",
				"pulse",
				"bounce"
			],
			aspect: ["video"],
			blur: [e0],
			breakpoint: [e0],
			color: [t0],
			container: [e0],
			"drop-shadow": [e0],
			ease: [
				"in",
				"out",
				"in-out"
			],
			font: [s0],
			"font-weight": [
				"thin",
				"extralight",
				"light",
				"normal",
				"medium",
				"semibold",
				"bold",
				"extrabold",
				"black"
			],
			"inset-shadow": [e0],
			leading: [
				"none",
				"tight",
				"snug",
				"normal",
				"relaxed",
				"loose"
			],
			perspective: [
				"dramatic",
				"near",
				"normal",
				"midrange",
				"distant",
				"none"
			],
			radius: [e0],
			shadow: [e0],
			spacing: ["px", Z],
			text: [e0],
			"text-shadow": [e0],
			tracking: [
				"tighter",
				"tight",
				"normal",
				"wide",
				"wider",
				"widest"
			]
		},
		classGroups: {
			aspect: [{ aspect: [
				"auto",
				"square",
				h1,
				Q,
				$,
				g
			] }],
			container: ["container"],
			"container-type": [{ "@container": [
				"",
				"normal",
				"size",
				$,
				Q
			] }],
			"container-named": [c0],
			columns: [{ columns: [
				Z,
				"auto",
				Q,
				$,
				s
			] }],
			"break-after": [{ "break-after": y() }],
			"break-before": [{ "break-before": y() }],
			"break-inside": [{ "break-inside": [
				"auto",
				"avoid",
				"avoid-page",
				"avoid-column"
			] }],
			"box-decoration": [{ "box-decoration": ["slice", "clone"] }],
			box: [{ box: ["border", "content"] }],
			display: [
				"block",
				"inline-block",
				"inline",
				"flex",
				"inline-flex",
				"table",
				"inline-table",
				"table-caption",
				"table-cell",
				"table-column",
				"table-column-group",
				"table-footer-group",
				"table-header-group",
				"table-row-group",
				"table-row",
				"flow-root",
				"grid",
				"inline-grid",
				"contents",
				"list-item",
				"hidden"
			],
			sr: ["sr-only"],
			"not-sr": ["not-sr-only"],
			float: [{ float: [
				"right",
				"left",
				"none",
				"start",
				"end"
			] }],
			clear: [{ clear: [
				"left",
				"right",
				"both",
				"none",
				"start",
				"end"
			] }],
			isolation: ["isolate", "isolation-auto"],
			contain: [{ contain: [
				"none",
				"content",
				"strict",
				$,
				Q
			] }],
			"contain-size": [{ contain: ["size", "inline-size"] }],
			"contain-layout": ["contain-layout"],
			"contain-paint": ["contain-paint"],
			"contain-style": ["contain-style"],
			"object-fit": [{ object: [
				"contain",
				"cover",
				"fill",
				"none",
				"scale-down"
			] }],
			"object-position": [{ object: x() }],
			overflow: [{ overflow: ee() }],
			"overflow-x": [{ "overflow-x": ee() }],
			"overflow-y": [{ "overflow-y": ee() }],
			overscroll: [{ overscroll: S() }],
			"overscroll-x": [{ "overscroll-x": S() }],
			"overscroll-y": [{ "overscroll-y": S() }],
			position: [
				"static",
				"fixed",
				"absolute",
				"relative",
				"sticky"
			],
			inset: [{ inset: w() }],
			"inset-x": [{ "inset-x": w() }],
			"inset-y": [{ "inset-y": w() }],
			start: [{
				"inset-s": w(),
				start: w()
			}],
			end: [{
				"inset-e": w(),
				end: w()
			}],
			"inset-bs": [{ "inset-bs": w() }],
			"inset-be": [{ "inset-be": w() }],
			top: [{ top: w() }],
			right: [{ right: w() }],
			bottom: [{ bottom: w() }],
			left: [{ left: w() }],
			visibility: [
				"visible",
				"invisible",
				"collapse"
			],
			z: [{ z: [
				g1,
				"auto",
				$,
				Q
			] }],
			basis: [{ basis: [
				h1,
				"full",
				"auto",
				s,
				...C()
			] }],
			"flex-direction": [{ flex: [
				"row",
				"row-reverse",
				"col",
				"col-reverse"
			] }],
			"flex-wrap": [{ flex: [
				"nowrap",
				"wrap",
				"wrap-reverse"
			] }],
			flex: [{ flex: [
				Z,
				h1,
				"auto",
				"initial",
				"none",
				$,
				Q
			] }],
			grow: [{ grow: [
				"",
				Z,
				$,
				Q
			] }],
			shrink: [{ shrink: [
				"",
				Z,
				$,
				Q
			] }],
			order: [{ order: [
				g1,
				"first",
				"last",
				"none",
				$,
				Q
			] }],
			"grid-cols": [{ "grid-cols": te() }],
			"col-start-end": [{ col: T() }],
			"col-start": [{ "col-start": ne() }],
			"col-end": [{ "col-end": ne() }],
			"grid-rows": [{ "grid-rows": te() }],
			"row-start-end": [{ row: T() }],
			"row-start": [{ "row-start": ne() }],
			"row-end": [{ "row-end": ne() }],
			"grid-flow": [{ "grid-flow": [
				"row",
				"col",
				"dense",
				"row-dense",
				"col-dense"
			] }],
			"auto-cols": [{ "auto-cols": E() }],
			"auto-rows": [{ "auto-rows": E() }],
			gap: [{ gap: C() }],
			"gap-x": [{ "gap-x": C() }],
			"gap-y": [{ "gap-y": C() }],
			"justify-content": [{ justify: [...re(), "normal"] }],
			"justify-items": [{ "justify-items": [...D(), "normal"] }],
			"justify-self": [{ "justify-self": ["auto", ...D()] }],
			"align-content": [{ content: ["normal", ...re()] }],
			"align-items": [{ items: [...D(), { baseline: ["", "last"] }] }],
			"align-self": [{ self: [
				"auto",
				...D(),
				{ baseline: ["", "last"] }
			] }],
			"place-content": [{ "place-content": re() }],
			"place-items": [{ "place-items": [...D(), "baseline"] }],
			"place-self": [{ "place-self": ["auto", ...D()] }],
			p: [{ p: C() }],
			px: [{ px: C() }],
			py: [{ py: C() }],
			ps: [{ ps: C() }],
			pe: [{ pe: C() }],
			pbs: [{ pbs: C() }],
			pbe: [{ pbe: C() }],
			pt: [{ pt: C() }],
			pr: [{ pr: C() }],
			pb: [{ pb: C() }],
			pl: [{ pl: C() }],
			m: [{ m: O() }],
			mx: [{ mx: O() }],
			my: [{ my: O() }],
			ms: [{ ms: O() }],
			me: [{ me: O() }],
			mbs: [{ mbs: O() }],
			mbe: [{ mbe: O() }],
			mt: [{ mt: O() }],
			mr: [{ mr: O() }],
			mb: [{ mb: O() }],
			ml: [{ ml: O() }],
			"space-x": [{ "space-x": C() }],
			"space-x-reverse": ["space-x-reverse"],
			"space-y": [{ "space-y": C() }],
			"space-y-reverse": ["space-y-reverse"],
			size: [{ size: ie() }],
			"inline-size": [{ inline: ["auto", ...k()] }],
			"min-inline-size": [{ "min-inline": ["auto", ...k()] }],
			"max-inline-size": [{ "max-inline": ["none", ...k()] }],
			"block-size": [{ block: ["auto", ...ae()] }],
			"min-block-size": [{ "min-block": ["auto", ...ae()] }],
			"max-block-size": [{ "max-block": ["none", ...ae()] }],
			w: [{ w: [
				s,
				"screen",
				...ie()
			] }],
			"min-w": [{ "min-w": [
				s,
				"screen",
				"none",
				...ie()
			] }],
			"max-w": [{ "max-w": [
				s,
				"screen",
				"none",
				"prose",
				{ screen: [o] },
				...ie()
			] }],
			h: [{ h: [
				"screen",
				"lh",
				...ie()
			] }],
			"min-h": [{ "min-h": [
				"screen",
				"lh",
				"none",
				...ie()
			] }],
			"max-h": [{ "max-h": [
				"screen",
				"lh",
				"none",
				...ie()
			] }],
			"font-size": [{ text: [
				"base",
				n,
				ev,
				u0
			] }],
			"font-smoothing": ["antialiased", "subpixel-antialiased"],
			"font-style": ["italic", "not-italic"],
			"font-weight": [{ font: [
				r,
				sv,
				p0
			] }],
			"font-stretch": [{ "font-stretch": [
				"ultra-condensed",
				"extra-condensed",
				"condensed",
				"semi-condensed",
				"normal",
				"semi-expanded",
				"expanded",
				"extra-expanded",
				"ultra-expanded",
				_1,
				$,
				Q
			] }],
			"font-family": [{ font: [
				nv,
				m0,
				t
			] }],
			"font-features": [{ "font-features": [$, Q] }],
			"fvn-normal": ["normal-nums"],
			"fvn-ordinal": ["ordinal"],
			"fvn-slashed-zero": ["slashed-zero"],
			"fvn-figure": ["lining-nums", "oldstyle-nums"],
			"fvn-spacing": ["proportional-nums", "tabular-nums"],
			"fvn-fraction": ["diagonal-fractions", "stacked-fractions"],
			tracking: [{ tracking: [
				i,
				$,
				Q
			] }],
			"line-clamp": [{ "line-clamp": [
				Z,
				"none",
				$,
				Q
			] }],
			leading: [{ leading: [
				"none",
				a,
				...C()
			] }],
			"list-image": [{ "list-image": [
				"none",
				$,
				Q
			] }],
			"list-style-position": [{ list: ["inside", "outside"] }],
			"list-style-type": [{ list: [
				"disc",
				"decimal",
				"none",
				$,
				Q
			] }],
			"text-alignment": [{ text: [
				"left",
				"center",
				"right",
				"justify",
				"start",
				"end"
			] }],
			"placeholder-color": [{ placeholder: A() }],
			"text-color": [{ text: A() }],
			"text-decoration": [
				"underline",
				"overline",
				"line-through",
				"no-underline"
			],
			"text-decoration-style": [{ decoration: [...ue(), "wavy"] }],
			"text-decoration-thickness": [{ decoration: [
				Z,
				"from-font",
				"auto",
				ev,
				rv,
				u0
			] }],
			"text-decoration-color": [{ decoration: A() }],
			"underline-offset": [{ "underline-offset": [
				Z,
				"auto",
				$,
				Q
			] }],
			"text-transform": [
				"uppercase",
				"lowercase",
				"capitalize",
				"normal-case"
			],
			"text-overflow": ["text-ellipsis", "text-clip"],
			truncate: ["truncate"],
			"text-wrap": [{ text: [
				"wrap",
				"nowrap",
				"balance",
				"pretty"
			] }],
			indent: [{ indent: C() }],
			"tab-size": [{ tab: [
				g1,
				$,
				Q
			] }],
			"vertical-align": [{ align: [
				"baseline",
				"top",
				"middle",
				"bottom",
				"text-top",
				"text-bottom",
				"sub",
				"super",
				$,
				Q
			] }],
			whitespace: [{ whitespace: [
				"normal",
				"nowrap",
				"pre",
				"pre-line",
				"pre-wrap",
				"break-spaces"
			] }],
			break: [{ break: [
				"normal",
				"words",
				"all",
				"keep"
			] }],
			wrap: [{ wrap: [
				"break-word",
				"anywhere",
				"normal"
			] }],
			hyphens: [{ hyphens: [
				"none",
				"manual",
				"auto"
			] }],
			content: [{ content: [
				"none",
				$,
				Q
			] }],
			"bg-attachment": [{ bg: [
				"fixed",
				"local",
				"scroll"
			] }],
			"bg-clip": [{ "bg-clip": [
				"border",
				"padding",
				"content",
				"text"
			] }],
			"bg-origin": [{ "bg-origin": [
				"border",
				"padding",
				"content"
			] }],
			"bg-position": [{ bg: oe() }],
			"bg-repeat": [{ bg: se() }],
			"bg-size": [{ bg: ce() }],
			"bg-image": [{ bg: [
				"none",
				{
					linear: [
						{ to: [
							"t",
							"tr",
							"r",
							"br",
							"b",
							"bl",
							"l",
							"tl"
						] },
						g1,
						$,
						Q
					],
					radial: [
						"",
						$,
						Q
					],
					conic: [
						"",
						g1,
						$,
						Q
					]
				},
				av,
				g0
			] }],
			"bg-color": [{ bg: A() }],
			"gradient-from-pos": [{ from: le() }],
			"gradient-via-pos": [{ via: le() }],
			"gradient-to-pos": [{ to: le() }],
			"gradient-from": [{ from: A() }],
			"gradient-via": [{ via: A() }],
			"gradient-to": [{ to: A() }],
			rounded: [{ rounded: j() }],
			"rounded-s": [{ "rounded-s": j() }],
			"rounded-e": [{ "rounded-e": j() }],
			"rounded-t": [{ "rounded-t": j() }],
			"rounded-r": [{ "rounded-r": j() }],
			"rounded-b": [{ "rounded-b": j() }],
			"rounded-l": [{ "rounded-l": j() }],
			"rounded-ss": [{ "rounded-ss": j() }],
			"rounded-se": [{ "rounded-se": j() }],
			"rounded-ee": [{ "rounded-ee": j() }],
			"rounded-es": [{ "rounded-es": j() }],
			"rounded-tl": [{ "rounded-tl": j() }],
			"rounded-tr": [{ "rounded-tr": j() }],
			"rounded-br": [{ "rounded-br": j() }],
			"rounded-bl": [{ "rounded-bl": j() }],
			"border-w": [{ border: M() }],
			"border-w-x": [{ "border-x": M() }],
			"border-w-y": [{ "border-y": M() }],
			"border-w-s": [{ "border-s": M() }],
			"border-w-e": [{ "border-e": M() }],
			"border-w-bs": [{ "border-bs": M() }],
			"border-w-be": [{ "border-be": M() }],
			"border-w-t": [{ "border-t": M() }],
			"border-w-r": [{ "border-r": M() }],
			"border-w-b": [{ "border-b": M() }],
			"border-w-l": [{ "border-l": M() }],
			"divide-x": [{ "divide-x": M() }],
			"divide-x-reverse": ["divide-x-reverse"],
			"divide-y": [{ "divide-y": M() }],
			"divide-y-reverse": ["divide-y-reverse"],
			"border-style": [{ border: [
				...ue(),
				"hidden",
				"none"
			] }],
			"divide-style": [{ divide: [
				...ue(),
				"hidden",
				"none"
			] }],
			"border-color": [{ border: A() }],
			"border-color-x": [{ "border-x": A() }],
			"border-color-y": [{ "border-y": A() }],
			"border-color-s": [{ "border-s": A() }],
			"border-color-e": [{ "border-e": A() }],
			"border-color-bs": [{ "border-bs": A() }],
			"border-color-be": [{ "border-be": A() }],
			"border-color-t": [{ "border-t": A() }],
			"border-color-r": [{ "border-r": A() }],
			"border-color-b": [{ "border-b": A() }],
			"border-color-l": [{ "border-l": A() }],
			"divide-color": [{ divide: A() }],
			"outline-style": [{ outline: [
				...ue(),
				"none",
				"hidden"
			] }],
			"outline-offset": [{ "outline-offset": [
				Z,
				$,
				Q
			] }],
			"outline-w": [{ outline: [
				"",
				Z,
				ev,
				u0
			] }],
			"outline-color": [{ outline: A() }],
			shadow: [{ shadow: [
				"",
				"inner",
				"none",
				u,
				ov,
				_0
			] }],
			"shadow-color": [{ shadow: A() }],
			"inset-shadow": [{ "inset-shadow": [
				"none",
				d,
				ov,
				_0
			] }],
			"inset-shadow-color": [{ "inset-shadow": A() }],
			"ring-w": [{ ring: M() }],
			"ring-w-inset": ["ring-inset"],
			"ring-color": [{ ring: A() }],
			"ring-offset-w": [{ "ring-offset": [Z, u0] }],
			"ring-offset-color": [{ "ring-offset": A() }],
			"inset-ring-w": [{ "inset-ring": M() }],
			"inset-ring-color": [{ "inset-ring": A() }],
			"text-shadow": [{ "text-shadow": [
				"none",
				f,
				ov,
				_0
			] }],
			"text-shadow-color": [{ "text-shadow": A() }],
			opacity: [{ opacity: [
				Z,
				$,
				Q
			] }],
			"mix-blend": [{ "mix-blend": [
				...de(),
				"plus-darker",
				"plus-lighter"
			] }],
			"bg-blend": [{ "bg-blend": de() }],
			"mask-clip": [{ "mask-clip": [
				"border",
				"padding",
				"content",
				"fill",
				"stroke",
				"view"
			] }, "mask-no-clip"],
			"mask-composite": [{ mask: [
				"add",
				"subtract",
				"intersect",
				"exclude"
			] }],
			"mask-image-linear-pos": [{ "mask-linear": [
				Z,
				$,
				Q
			] }],
			"mask-image-linear-from-pos": [{ "mask-linear-from": N() }],
			"mask-image-linear-to-pos": [{ "mask-linear-to": N() }],
			"mask-image-linear-from-color": [{ "mask-linear-from": A() }],
			"mask-image-linear-to-color": [{ "mask-linear-to": A() }],
			"mask-image-t-from-pos": [{ "mask-t-from": N() }],
			"mask-image-t-to-pos": [{ "mask-t-to": N() }],
			"mask-image-t-from-color": [{ "mask-t-from": A() }],
			"mask-image-t-to-color": [{ "mask-t-to": A() }],
			"mask-image-r-from-pos": [{ "mask-r-from": N() }],
			"mask-image-r-to-pos": [{ "mask-r-to": N() }],
			"mask-image-r-from-color": [{ "mask-r-from": A() }],
			"mask-image-r-to-color": [{ "mask-r-to": A() }],
			"mask-image-b-from-pos": [{ "mask-b-from": N() }],
			"mask-image-b-to-pos": [{ "mask-b-to": N() }],
			"mask-image-b-from-color": [{ "mask-b-from": A() }],
			"mask-image-b-to-color": [{ "mask-b-to": A() }],
			"mask-image-l-from-pos": [{ "mask-l-from": N() }],
			"mask-image-l-to-pos": [{ "mask-l-to": N() }],
			"mask-image-l-from-color": [{ "mask-l-from": A() }],
			"mask-image-l-to-color": [{ "mask-l-to": A() }],
			"mask-image-x-from-pos": [{ "mask-x-from": N() }],
			"mask-image-x-to-pos": [{ "mask-x-to": N() }],
			"mask-image-x-from-color": [{ "mask-x-from": A() }],
			"mask-image-x-to-color": [{ "mask-x-to": A() }],
			"mask-image-y-from-pos": [{ "mask-y-from": N() }],
			"mask-image-y-to-pos": [{ "mask-y-to": N() }],
			"mask-image-y-from-color": [{ "mask-y-from": A() }],
			"mask-image-y-to-color": [{ "mask-y-to": A() }],
			"mask-image-radial": [{ "mask-radial": [$, Q] }],
			"mask-image-radial-from-pos": [{ "mask-radial-from": N() }],
			"mask-image-radial-to-pos": [{ "mask-radial-to": N() }],
			"mask-image-radial-from-color": [{ "mask-radial-from": A() }],
			"mask-image-radial-to-color": [{ "mask-radial-to": A() }],
			"mask-image-radial-shape": [{ mask: ["circle", "ellipse"] }],
			"mask-image-radial-size": [{ "mask-radial": [{
				closest: ["side", "corner"],
				farthest: ["side", "corner"]
			}] }],
			"mask-image-radial-pos": [{ "mask-radial-at": x() }],
			"mask-image-conic-pos": [{ "mask-conic": [
				Z,
				$,
				Q
			] }],
			"mask-image-conic-from-pos": [{ "mask-conic-from": N() }],
			"mask-image-conic-to-pos": [{ "mask-conic-to": N() }],
			"mask-image-conic-from-color": [{ "mask-conic-from": A() }],
			"mask-image-conic-to-color": [{ "mask-conic-to": A() }],
			"mask-mode": [{ mask: [
				"alpha",
				"luminance",
				"match"
			] }],
			"mask-origin": [{ "mask-origin": [
				"border",
				"padding",
				"content",
				"fill",
				"stroke",
				"view"
			] }],
			"mask-position": [{ mask: oe() }],
			"mask-repeat": [{ mask: se() }],
			"mask-size": [{ mask: ce() }],
			"mask-type": [{ "mask-type": ["alpha", "luminance"] }],
			"mask-image": [{ mask: [
				"none",
				$,
				Q
			] }],
			filter: [{ filter: [
				"",
				"none",
				$,
				Q
			] }],
			blur: [{ blur: fe() }],
			brightness: [{ brightness: [
				Z,
				$,
				Q
			] }],
			contrast: [{ contrast: [
				Z,
				$,
				Q
			] }],
			"drop-shadow": [{ "drop-shadow": [
				"",
				"none",
				p,
				ov,
				_0
			] }],
			"drop-shadow-color": [{ "drop-shadow": A() }],
			grayscale: [{ grayscale: [
				"",
				Z,
				$,
				Q
			] }],
			"hue-rotate": [{ "hue-rotate": [
				Z,
				$,
				Q
			] }],
			invert: [{ invert: [
				"",
				Z,
				$,
				Q
			] }],
			saturate: [{ saturate: [
				Z,
				$,
				Q
			] }],
			sepia: [{ sepia: [
				"",
				Z,
				$,
				Q
			] }],
			"backdrop-filter": [{ "backdrop-filter": [
				"",
				"none",
				$,
				Q
			] }],
			"backdrop-blur": [{ "backdrop-blur": fe() }],
			"backdrop-brightness": [{ "backdrop-brightness": [
				Z,
				$,
				Q
			] }],
			"backdrop-contrast": [{ "backdrop-contrast": [
				Z,
				$,
				Q
			] }],
			"backdrop-grayscale": [{ "backdrop-grayscale": [
				"",
				Z,
				$,
				Q
			] }],
			"backdrop-hue-rotate": [{ "backdrop-hue-rotate": [
				Z,
				$,
				Q
			] }],
			"backdrop-invert": [{ "backdrop-invert": [
				"",
				Z,
				$,
				Q
			] }],
			"backdrop-opacity": [{ "backdrop-opacity": [
				Z,
				$,
				Q
			] }],
			"backdrop-saturate": [{ "backdrop-saturate": [
				Z,
				$,
				Q
			] }],
			"backdrop-sepia": [{ "backdrop-sepia": [
				"",
				Z,
				$,
				Q
			] }],
			"border-collapse": [{ border: ["collapse", "separate"] }],
			"border-spacing": [{ "border-spacing": C() }],
			"border-spacing-x": [{ "border-spacing-x": C() }],
			"border-spacing-y": [{ "border-spacing-y": C() }],
			"table-layout": [{ table: ["auto", "fixed"] }],
			caption: [{ caption: ["top", "bottom"] }],
			transition: [{ transition: [
				"",
				"all",
				"colors",
				"opacity",
				"shadow",
				"transform",
				"none",
				$,
				Q
			] }],
			"transition-behavior": [{ transition: ["normal", "discrete"] }],
			duration: [{ duration: [
				Z,
				"initial",
				$,
				Q
			] }],
			ease: [{ ease: [
				"linear",
				"initial",
				_,
				$,
				Q
			] }],
			delay: [{ delay: [
				Z,
				$,
				Q
			] }],
			animate: [{ animate: [
				"none",
				v,
				$,
				Q
			] }],
			backface: [{ backface: ["hidden", "visible"] }],
			perspective: [{ perspective: [
				h,
				$,
				Q
			] }],
			"perspective-origin": [{ "perspective-origin": x() }],
			rotate: [{ rotate: pe() }],
			"rotate-x": [{ "rotate-x": pe() }],
			"rotate-y": [{ "rotate-y": pe() }],
			"rotate-z": [{ "rotate-z": pe() }],
			scale: [{ scale: me() }],
			"scale-x": [{ "scale-x": me() }],
			"scale-y": [{ "scale-y": me() }],
			"scale-z": [{ "scale-z": me() }],
			"scale-3d": ["scale-3d"],
			skew: [{ skew: he() }],
			"skew-x": [{ "skew-x": he() }],
			"skew-y": [{ "skew-y": he() }],
			transform: [{ transform: [
				$,
				Q,
				"",
				"none",
				"gpu",
				"cpu"
			] }],
			"transform-origin": [{ origin: x() }],
			"transform-style": [{ transform: ["3d", "flat"] }],
			"transform-box": [{ transform: [
				"content",
				"border",
				"fill",
				"stroke",
				"view"
			] }],
			translate: [{ translate: ge() }],
			"translate-x": [{ "translate-x": ge() }],
			"translate-y": [{ "translate-y": ge() }],
			"translate-z": [{ "translate-z": ge() }],
			"translate-none": ["translate-none"],
			"translate-3d": ["translate-3d"],
			zoom: [{ zoom: [
				g1,
				$,
				Q
			] }],
			accent: [{ accent: A() }],
			appearance: [{ appearance: ["none", "auto"] }],
			"caret-color": [{ caret: A() }],
			"color-scheme": [{ scheme: [
				"normal",
				"dark",
				"light",
				"light-dark",
				"only-dark",
				"only-light"
			] }],
			cursor: [{ cursor: [
				"auto",
				"default",
				"pointer",
				"wait",
				"text",
				"move",
				"help",
				"not-allowed",
				"none",
				"context-menu",
				"progress",
				"cell",
				"crosshair",
				"vertical-text",
				"alias",
				"copy",
				"no-drop",
				"grab",
				"grabbing",
				"all-scroll",
				"col-resize",
				"row-resize",
				"n-resize",
				"e-resize",
				"s-resize",
				"w-resize",
				"ne-resize",
				"nw-resize",
				"se-resize",
				"sw-resize",
				"ew-resize",
				"ns-resize",
				"nesw-resize",
				"nwse-resize",
				"zoom-in",
				"zoom-out",
				$,
				Q
			] }],
			"field-sizing": [{ "field-sizing": ["fixed", "content"] }],
			"pointer-events": [{ "pointer-events": ["auto", "none"] }],
			resize: [{ resize: [
				"none",
				"",
				"y",
				"x"
			] }],
			"scroll-behavior": [{ scroll: ["auto", "smooth"] }],
			"scrollbar-thumb-color": [{ "scrollbar-thumb": A() }],
			"scrollbar-track-color": [{ "scrollbar-track": A() }],
			"scrollbar-gutter": [{ "scrollbar-gutter": [
				"auto",
				"stable",
				"both"
			] }],
			"scrollbar-w": [{ scrollbar: [
				"auto",
				"thin",
				"none"
			] }],
			"scroll-m": [{ "scroll-m": C() }],
			"scroll-mx": [{ "scroll-mx": C() }],
			"scroll-my": [{ "scroll-my": C() }],
			"scroll-ms": [{ "scroll-ms": C() }],
			"scroll-me": [{ "scroll-me": C() }],
			"scroll-mbs": [{ "scroll-mbs": C() }],
			"scroll-mbe": [{ "scroll-mbe": C() }],
			"scroll-mt": [{ "scroll-mt": C() }],
			"scroll-mr": [{ "scroll-mr": C() }],
			"scroll-mb": [{ "scroll-mb": C() }],
			"scroll-ml": [{ "scroll-ml": C() }],
			"scroll-p": [{ "scroll-p": C() }],
			"scroll-px": [{ "scroll-px": C() }],
			"scroll-py": [{ "scroll-py": C() }],
			"scroll-ps": [{ "scroll-ps": C() }],
			"scroll-pe": [{ "scroll-pe": C() }],
			"scroll-pbs": [{ "scroll-pbs": C() }],
			"scroll-pbe": [{ "scroll-pbe": C() }],
			"scroll-pt": [{ "scroll-pt": C() }],
			"scroll-pr": [{ "scroll-pr": C() }],
			"scroll-pb": [{ "scroll-pb": C() }],
			"scroll-pl": [{ "scroll-pl": C() }],
			"snap-align": [{ snap: [
				"start",
				"end",
				"center",
				"align-none"
			] }],
			"snap-stop": [{ snap: ["normal", "always"] }],
			"snap-type": [{ snap: [
				"none",
				"x",
				"y",
				"both"
			] }],
			"snap-strictness": [{ snap: ["mandatory", "proximity"] }],
			touch: [{ touch: [
				"auto",
				"none",
				"manipulation"
			] }],
			"touch-x": [{ "touch-pan": [
				"x",
				"left",
				"right"
			] }],
			"touch-y": [{ "touch-pan": [
				"y",
				"up",
				"down"
			] }],
			"touch-pz": ["touch-pinch-zoom"],
			select: [{ select: [
				"none",
				"text",
				"all",
				"auto"
			] }],
			"will-change": [{ "will-change": [
				"auto",
				"scroll",
				"contents",
				"transform",
				$,
				Q
			] }],
			fill: [{ fill: ["none", ...A()] }],
			"stroke-w": [{ stroke: [
				Z,
				ev,
				u0,
				f0
			] }],
			stroke: [{ stroke: ["none", ...A()] }],
			"forced-color-adjust": [{ "forced-color-adjust": ["auto", "none"] }]
		},
		conflictingClassGroups: {
			"container-named": ["container-type"],
			overflow: ["overflow-x", "overflow-y"],
			overscroll: ["overscroll-x", "overscroll-y"],
			inset: [
				"inset-x",
				"inset-y",
				"inset-bs",
				"inset-be",
				"start",
				"end",
				"top",
				"right",
				"bottom",
				"left"
			],
			"inset-x": [
				"start",
				"end",
				"right",
				"left"
			],
			"inset-y": [
				"inset-bs",
				"inset-be",
				"top",
				"bottom"
			],
			flex: [
				"basis",
				"grow",
				"shrink"
			],
			gap: ["gap-x", "gap-y"],
			"place-content": ["align-content", "justify-content"],
			"place-items": ["align-items", "justify-items"],
			"place-self": ["align-self", "justify-self"],
			p: [
				"px",
				"py",
				"ps",
				"pe",
				"pbs",
				"pbe",
				"pt",
				"pr",
				"pb",
				"pl"
			],
			px: [
				"ps",
				"pe",
				"pr",
				"pl"
			],
			py: [
				"pbs",
				"pbe",
				"pt",
				"pb"
			],
			m: [
				"mx",
				"my",
				"ms",
				"me",
				"mbs",
				"mbe",
				"mt",
				"mr",
				"mb",
				"ml"
			],
			mx: [
				"ms",
				"me",
				"mr",
				"ml"
			],
			my: [
				"mbs",
				"mbe",
				"mt",
				"mb"
			],
			size: ["w", "h"],
			"font-size": ["leading"],
			"fvn-normal": [
				"fvn-ordinal",
				"fvn-slashed-zero",
				"fvn-figure",
				"fvn-spacing",
				"fvn-fraction"
			],
			"fvn-ordinal": ["fvn-normal"],
			"fvn-slashed-zero": ["fvn-normal"],
			"fvn-figure": ["fvn-normal"],
			"fvn-spacing": ["fvn-normal"],
			"fvn-fraction": ["fvn-normal"],
			"line-clamp": ["display", "overflow"],
			truncate: [
				"text-overflow",
				"overflow",
				"overflow-x",
				"overflow-y",
				"whitespace"
			],
			sr: /* @__PURE__ */ "not-sr.position.size.w.h.p.px.py.ps.pe.pbs.pbe.pt.pr.pb.pl.m.mx.my.ms.me.mbs.mbe.mt.mr.mb.ml.overflow.overflow-x.overflow-y.whitespace".split("."),
			"not-sr": ["sr"],
			rounded: [
				"rounded-s",
				"rounded-e",
				"rounded-t",
				"rounded-r",
				"rounded-b",
				"rounded-l",
				"rounded-ss",
				"rounded-se",
				"rounded-ee",
				"rounded-es",
				"rounded-tl",
				"rounded-tr",
				"rounded-br",
				"rounded-bl"
			],
			"rounded-s": ["rounded-ss", "rounded-es"],
			"rounded-e": ["rounded-se", "rounded-ee"],
			"rounded-t": ["rounded-tl", "rounded-tr"],
			"rounded-r": ["rounded-tr", "rounded-br"],
			"rounded-b": ["rounded-br", "rounded-bl"],
			"rounded-l": ["rounded-tl", "rounded-bl"],
			"border-spacing": ["border-spacing-x", "border-spacing-y"],
			"border-w": [
				"border-w-x",
				"border-w-y",
				"border-w-s",
				"border-w-e",
				"border-w-bs",
				"border-w-be",
				"border-w-t",
				"border-w-r",
				"border-w-b",
				"border-w-l"
			],
			"border-w-x": [
				"border-w-s",
				"border-w-e",
				"border-w-r",
				"border-w-l"
			],
			"border-w-y": [
				"border-w-bs",
				"border-w-be",
				"border-w-t",
				"border-w-b"
			],
			"border-color": [
				"border-color-x",
				"border-color-y",
				"border-color-s",
				"border-color-e",
				"border-color-bs",
				"border-color-be",
				"border-color-t",
				"border-color-r",
				"border-color-b",
				"border-color-l"
			],
			"border-color-x": [
				"border-color-s",
				"border-color-e",
				"border-color-r",
				"border-color-l"
			],
			"border-color-y": [
				"border-color-bs",
				"border-color-be",
				"border-color-t",
				"border-color-b"
			],
			"mask-image-x-from-pos": ["mask-image-r-from-pos", "mask-image-l-from-pos"],
			"mask-image-x-to-pos": ["mask-image-r-to-pos", "mask-image-l-to-pos"],
			"mask-image-x-from-color": ["mask-image-r-from-color", "mask-image-l-from-color"],
			"mask-image-x-to-color": ["mask-image-r-to-color", "mask-image-l-to-color"],
			"mask-image-y-from-pos": ["mask-image-t-from-pos", "mask-image-b-from-pos"],
			"mask-image-y-to-pos": ["mask-image-t-to-pos", "mask-image-b-to-pos"],
			"mask-image-y-from-color": ["mask-image-t-from-color", "mask-image-b-from-color"],
			"mask-image-y-to-color": ["mask-image-t-to-color", "mask-image-b-to-color"],
			translate: [
				"translate-x",
				"translate-y",
				"translate-none"
			],
			"translate-none": [
				"translate",
				"translate-x",
				"translate-y",
				"translate-z",
				"translate-3d"
			],
			"translate-x": ["translate-none"],
			"translate-y": ["translate-none"],
			"translate-z": ["translate-none"],
			"translate-3d": ["translate-none"],
			"scroll-m": [
				"scroll-mx",
				"scroll-my",
				"scroll-ms",
				"scroll-me",
				"scroll-mbs",
				"scroll-mbe",
				"scroll-mt",
				"scroll-mr",
				"scroll-mb",
				"scroll-ml"
			],
			"scroll-mx": [
				"scroll-ms",
				"scroll-me",
				"scroll-mr",
				"scroll-ml"
			],
			"scroll-my": [
				"scroll-mbs",
				"scroll-mbe",
				"scroll-mt",
				"scroll-mb"
			],
			"scroll-p": [
				"scroll-px",
				"scroll-py",
				"scroll-ps",
				"scroll-pe",
				"scroll-pbs",
				"scroll-pbe",
				"scroll-pt",
				"scroll-pr",
				"scroll-pb",
				"scroll-pl"
			],
			"scroll-px": [
				"scroll-ps",
				"scroll-pe",
				"scroll-pr",
				"scroll-pl"
			],
			"scroll-py": [
				"scroll-pbs",
				"scroll-pbe",
				"scroll-pt",
				"scroll-pb"
			],
			contain: [
				"contain-size",
				"contain-layout",
				"contain-paint",
				"contain-style"
			],
			"contain-size": ["contain"],
			"contain-layout": ["contain"],
			"contain-paint": ["contain"],
			"contain-style": ["contain"],
			touch: [
				"touch-x",
				"touch-y",
				"touch-pz"
			],
			"touch-x": ["touch"],
			"touch-y": ["touch"],
			"touch-pz": ["touch"]
		},
		conflictingClassGroupModifiers: { "font-size": ["leading"] },
		postfixLookupClassGroups: ["container-type"],
		orderSensitiveModifiers: [
			"*",
			"**",
			"after",
			"backdrop",
			"before",
			"details-content",
			"file",
			"first-letter",
			"first-line",
			"marker",
			"placeholder",
			"selection"
		]
	};
});
// src/lib/utils.ts
function ny(...e) {
	return ty(ag(e));
}
// src/components/ui/Button.vue?vue&type=script&setup=true&lang.ts
var ry = ["disabled"], 
// src/components/ui/Button.vue
iy = /*@__PURE__*/ hc({
	__name: "Button",
	props: {
		variant: {
			default: "primary",
			type: null
		},
		size: {
			default: "md",
			type: null
		},
		class: { type: String },
		disabled: {
			type: Boolean,
			default: !1
		}
	},
	emits: ["click"],
	setup(e, { emit: t }) {
		let n = e, r = t, i = tg(() => ny(lg({
			variant: n.variant,
			size: n.size
		}), n.disabled && "pointer-events-none opacity-50", n.class));
		function a(e) {
			n.disabled || r("click", e);
		}
		return (t, n) => (tm(), om("button", {
			type: "button",
			class: N(i.value),
			disabled: e.disabled,
			onClick: a
		}, [cu(t.$slots, "default")], 10, ry));
	}
}), 
// src/components/ui/badge.variants.ts
ay = cg("inline-flex items-center rounded-full font-semibold leading-tight transition-all duration-200 ease-in-out h-fit", {
	variants: {
		variant: {
			green: "bg-unraid-green-200 text-unraid-green-800",
			red: "bg-unraid-red text-white",
			gray: "bg-gray-200 text-gray-800",
			orange: "bg-orange text-white"
		},
		size: {
			sm: "text-sm px-2 py-1 gap-2",
			md: "text-base px-3 py-2 gap-2"
		}
	},
	defaultVariants: {
		variant: "gray",
		size: "sm"
	}
}), 
// src/components/ui/Badge.vue
oy = /*@__PURE__*/ hc({
	__name: "Badge",
	props: {
		variant: {
			default: "gray",
			type: null
		},
		size: {
			default: "sm",
			type: null
		},
		class: {
			default: "",
			type: String
		}
	},
	setup(e) {
		let t = e, n = tg(() => ay({
			variant: t.variant,
			size: t.size
		}));
		return (e, r) => (tm(), om("span", { class: N([n.value, t.class]) }, [cu(e.$slots, "default")], 2));
	}
}), 
// src/graphql-client.ts
sy = class extends Error {
	errors;
	constructor(e, t) {
		super(e), this.errors = t;
	}
}, cy = null;
async function ly(e, t) {
	let n = await fetch("/graphql", {
		method: "POST",
		credentials: "include",
		headers: {
			"Content-Type": "application/json",
			"x-csrf-token": window.csrf_token ?? ""
		},
		body: JSON.stringify({
			query: e,
			variables: t
		})
	});
	if (!n.ok) throw Error(`GraphQL request failed: HTTP ${n.status}`);
	let r = await n.json();
	if (r.errors?.length) throw new sy(r.errors[0]?.message ?? "GraphQL error", r.errors);
	return r.data;
}
var uy = (e) => new Promise((t) => setTimeout(t, e));
function dy(e) {
	let t = e.replace(/^\s*(?:#[^\n]*\n\s*)*/, "");
	return t.startsWith("query") || t.startsWith("{");
}
async function fy(e, t) {
	await (window.csrf_token ? Promise.resolve() : cy ??= new Promise((e) => {
		let t = Date.now() + 2e3, n = () => {
			window.csrf_token || Date.now() >= t ? e() : setTimeout(n, 20);
		};
		n();
	}));
	try {
		return await ly(e, t);
	} catch (n) {
		if (n instanceof sy || !dy(e)) throw n;
		return await uy(300), ly(e, t);
	}
}
export { ae as $, tc as A, ca as B, nh as C, hl as D, gl as E, gs as F, da as G, no as H, _s as I, O as J, fa as K, B as L, cu as M, fd as N, _l as O, ac as P, me as Q, ea as R, nc as S, eu as T, _a as U, R as V, pa as W, u as X, s as Y, D as Z, J as _, K as a, p as at, oh as b, pm as c, _ as ct, sm as d, oe as dt, d as et, gm as f, N as ft, mm as g, n as gt, hm as h, ie as ht, ny as i, S as it, su as j, tm as k, tg as l, et as lt, sp as m, it as mt, oy as n, o as nt, G as o, pe as ot, om as p, j as pt, E as q, iy as r, a as rt, mo as s, g as st, fy as t, h as tt, fm as u, tt as ut, al as v, as as w, ng as x, hc as y, sa as z };
