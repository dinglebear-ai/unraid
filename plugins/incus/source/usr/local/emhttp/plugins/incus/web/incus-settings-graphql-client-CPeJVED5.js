// node_modules/@vue/shared/dist/shared.esm-bundler.js
// @__NO_SIDE_EFFECTS__
function e(e) {
	let t = /* @__PURE__ */ Object.create(null);
	for (let n of e.split(",")) t[n] = 1;
	return (e) => e in t;
}
var T = {}, ce = [], N = () => {}, i = () => !1, a = (e) => e.charCodeAt(0) === 111 && e.charCodeAt(1) === 110 && (e.charCodeAt(2) > 122 || e.charCodeAt(2) < 97), o = (e) => e.startsWith("onUpdate:"), s = Object.assign, c = (e, t) => {
	let n = e.indexOf(t);
	n > -1 && e.splice(n, 1);
}, l = Object.prototype.hasOwnProperty, u = (e, t) => l.call(e, t), d = Array.isArray, f = (e) => x(e) === "[object Map]", p = (e) => x(e) === "[object Set]", m = (e) => x(e) === "[object Date]", h = (e) => typeof e == "function", g = (e) => typeof e == "string", _ = (e) => typeof e == "symbol", v = (e) => typeof e == "object" && !!e, y = (e) => (v(e) || h(e)) && h(e.then) && h(e.catch), b = Object.prototype.toString, x = (e) => b.call(e), S = (e) => x(e).slice(8, -1), ee = (e) => x(e) === "[object Object]", C = (e) => g(e) && e !== "NaN" && e[0] !== "-" && "" + parseInt(e, 10) === e, w = /* @__PURE__ */ e(",key,ref,ref_for,ref_key,onVnodeBeforeMount,onVnodeMounted,onVnodeBeforeUpdate,onVnodeUpdated,onVnodeBeforeUnmount,onVnodeUnmounted"), te = 1e4, t = (e) => {
	let t = /* @__PURE__ */ Object.create(null), n = 0;
	return ((r) => {
		let i = t[r];
		return i === void 0 ? (++n > te && (t = /* @__PURE__ */ Object.create(null), n = 1), t[r] = e(r)) : i;
	});
}, ne = /-\w/g, re = /* @__PURE__ */ t((e) => e.replace(ne, (e) => e.slice(1).toUpperCase())), ie = /\B([A-Z])/g, E = /* @__PURE__ */ t((e) => e.replace(ie, "-$1").toLowerCase()), D = /* @__PURE__ */ t((e) => e.charAt(0).toUpperCase() + e.slice(1)), ae = /* @__PURE__ */ t((e) => e ? `on${D(e)}` : ""), O = (e, t) => !Object.is(e, t), oe = (e, ...t) => {
	for (let n = 0; n < e.length; n++) e[n](...t);
}, k = (e, t, n, r = !1) => {
	Object.defineProperty(e, t, {
		configurable: !0,
		enumerable: !1,
		writable: r,
		value: n
	});
}, se = (e) => {
	let t = parseFloat(e);
	return isNaN(t) ? e : t;
}, n = (e) => {
	let t = g(e) ? Number(e) : NaN;
	return isNaN(t) ? e : t;
}, le, ue = () => le ||= typeof globalThis < "u" ? globalThis : typeof self < "u" ? self : typeof window < "u" ? window : typeof global < "u" ? global : {};
function A(e) {
	if (d(e)) {
		let t = {};
		for (let n = 0; n < e.length; n++) {
			let r = e[n], i = g(r) ? M(r) : A(r);
			if (i) for (let e in i) t[e] = i[e];
		}
		return t;
	}
	if (g(e) || v(e)) return e;
}
var j = /;(?![^(]*\))/g, de = /:([^]+)/, fe = /"(?:[^"\\]|\\[^])*"|'(?:[^'\\]|\\[^])*'|\\[^]|\/\*[^]*?\*\//g;
function M(e) {
	let t = {};
	return e.replace(fe, (e) => e.startsWith("/*") ? "" : e).split(j).forEach((e) => {
		if (e) {
			let n = e.split(de);
			n.length > 1 && (t[n[0].trim()] = n[1].trim());
		}
	}), t;
}
function pe(e) {
	let t = "";
	if (g(e)) t = e;
	else if (d(e)) for (let n = 0; n < e.length; n++) {
		let r = pe(e[n]);
		r && (t += r + " ");
	}
	else if (v(e)) for (let n in e) e[n] && (t += n + " ");
	return t.trim();
}
var r = "itemscope,allowfullscreen,disablepictureinpicture,disableremoteplayback,formnovalidate,ismap,nomodule,novalidate,playsinline,readonly", me = /* @__PURE__ */ e(r);
r + "";
function he(e) {
	return !!e || e === "";
}
function P(e, t, n) {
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
	return r || i ? r && i ? e.getTime() === t.getTime() : !1 : (r = _(e), i = _(t), r || i ? e === t : (r = d(e), i = d(t), r || i ? r && i ? _e(e, t, n, P) : !1 : (r = v(e), i = v(t), r || i ? !r || !i ? !1 : _e(e, t, n, ge) : String(e) === String(t))));
}
function tt(e, t) {
	return e.findIndex((e) => et(e, t));
}
function nt(e) {
	return Object.getPrototypeOf(e) === null && e[Symbol.toPrimitive] == null && typeof e.toString != "function" && typeof e.valueOf != "function" ? x(e) : String(e);
}
var rt = (e) => !!(e && e.__v_isRef === !0), it = (e) => g(e) ? e : e == null ? "" : d(e) || v(e) && (e.toString === b || !h(e.toString)) ? rt(e) ? it(e.value) : JSON.stringify(e, at, 2) : String(e), at = (e, t) => rt(t) ? at(e, t.value) : f(t) ? { [`Map(${t.size})`]: [...t.entries()].reduce((e, [t, n], r) => (e[ot(t, r) + " =>"] = n, e), {}) } : p(t) ? { [`Set(${t.size})`]: [...t.values()].map((e) => ot(e)) } : _(t) ? ot(t) : v(t) && !d(t) && !ee(t) ? String(t) : t, ot = (e, t = "") => _(e) ? `Symbol(${e.description ?? t})` : e, 
// node_modules/@vue/reactivity/dist/reactivity.esm-bundler.js
F, st = class {
	constructor(e = !1) {
		this.detached = e, this._active = !0, this._on = 0, this.effects = [], this.cleanups = [], this._isPaused = !1, this._warnOnRun = !0, this.__v_skip = !0, !e && F && (F.active ? (this.parent = F, this.index = (F.scopes || (F.scopes = [])).push(this) - 1) : (this._active = !1, this._warnOnRun = !1));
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
			let t = F;
			try {
				return F = this, e();
			} finally {
				F = t;
			}
		}
	}
	on() {
		++this._on === 1 && (this.prevScope = F, F = this);
	}
	off() {
		if (this._on > 0 && --this._on === 0) {
			if (F === this) F = this.prevScope;
			else {
				let e = F;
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
function ct(e, t = !1) {
	F && (F.active ? F.cleanups.push(e) : e());
}
var I, lt = /* @__PURE__ */ new WeakSet(), ut = class {
	constructor(e) {
		this.fn = e, this.deps = void 0, this.depsTail = void 0, this.flags = 5, this.next = void 0, this.cleanup = void 0, this.scheduler = void 0, F && (F.active ? F.effects.push(this) : this.flags &= -2);
	}
	pause() {
		this.flags |= 64;
	}
	resume() {
		this.flags & 64 && (this.flags &= -65, lt.has(this) && (lt.delete(this), this.trigger()));
	}
	notify() {
		this.flags & 2 && !(this.flags & 32) || this.flags & 8 || mt(this);
	}
	run() {
		if (!(this.flags & 1)) return this.fn();
		this.flags |= 2, un(this), _t(this);
		let e = I, t = on;
		I = this, on = !0;
		try {
			return this.fn();
		} finally {
			en(this), I = e, on = t, this.flags &= -3;
		}
	}
	stop() {
		if (this.flags & 1) {
			for (let e = this.deps; e; e = e.nextDep) rn(e);
			this.deps = this.depsTail = void 0, un(this), this.onStop && this.onStop(), this.flags &= -2;
		}
	}
	trigger() {
		this.flags & 64 ? lt.add(this) : this.scheduler ? this.scheduler() : this.runIfDirty();
	}
	runIfDirty() {
		tn(this) && this.run();
	}
	get dirty() {
		return tn(this);
	}
}, dt = 0, ft, pt;
function mt(e, t = !1) {
	e.flags |= 8, t ? (e.next = pt, pt = e) : (e.next = ft, ft = e);
}
function ht() {
	dt++;
}
function gt() {
	if (--dt > 0) return;
	if (pt) {
		let e = pt;
		for (pt = void 0; e;) {
			let t = e.next;
			e.next = void 0, e.flags &= -9, e = t;
		}
	}
	let e;
	for (; ft;) {
		let t = ft;
		for (ft = void 0; t;) {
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
function _t(e) {
	for (let t = e.deps; t; t = t.nextDep) t.version = -1, t.prevActiveLink = t.dep.activeLink, t.dep.activeLink = t;
}
function en(e) {
	let t, n = e.depsTail, r = n;
	for (; r;) {
		let e = r.prevDep;
		r.version === -1 ? (r === n && (n = e), rn(r), an(r)) : t = r, r.dep.activeLink = r.prevActiveLink, r.prevActiveLink = void 0, r = e;
	}
	e.deps = t, e.depsTail = n;
}
function tn(e) {
	for (let t = e.deps; t; t = t.nextDep) if (t.dep.version !== t.version || t.dep.computed && (nn(t.dep.computed) || t.dep.version !== t.version)) return !0;
	return !!e._dirty;
}
function nn(e) {
	if (e.flags & 4 && !(e.flags & 16) || (e.flags &= -17, e.globalVersion === dn) || (e.globalVersion = dn, !e.isSSR && e.flags & 128 && (!e.deps && !e._dirty || !tn(e)))) return;
	e.flags |= 2;
	let t = e.dep, n = I, r = on;
	I = e, on = !0;
	try {
		_t(e);
		let n = e.fn(e._value);
		(t.version === 0 || O(n, e._value)) && (e.flags |= 128, e._value = n, t.version++);
	} catch (e) {
		throw t.version++, e;
	} finally {
		I = n, on = r, en(e), e.flags &= -3;
	}
}
function rn(e, t = !1) {
	let { dep: n, prevSub: r, nextSub: i } = e;
	if (r && (r.nextSub = i, e.prevSub = void 0), i && (i.prevSub = r, e.nextSub = void 0), n.subs === e && (n.subs = r, !r && n.computed)) {
		n.computed.flags &= -5;
		for (let e = n.computed.deps; e; e = e.nextDep) rn(e, !0);
	}
	!t && !--n.sc && n.map && n.map.delete(n.key);
}
function an(e) {
	let { prevDep: t, nextDep: n } = e;
	t && (t.nextDep = n, e.prevDep = void 0), n && (n.prevDep = t, e.nextDep = void 0);
}
var on = !0, sn = [];
function cn() {
	sn.push(on), on = !1;
}
function ln() {
	let e = sn.pop();
	on = e === void 0 || e;
}
function un(e) {
	let { cleanup: t } = e;
	if (e.cleanup = void 0, t) {
		let e = I;
		I = void 0;
		try {
			t();
		} finally {
			I = e;
		}
	}
}
var dn = 0, fn = class {
	constructor(e, t) {
		this.sub = e, this.dep = t, this.version = t.version, this.nextDep = this.prevDep = this.nextSub = this.prevSub = this.prevActiveLink = void 0;
	}
}, pn = class {
	constructor(e) {
		this.computed = e, this.version = 0, this.activeLink = void 0, this.subs = void 0, this.map = void 0, this.key = void 0, this.sc = 0, this.__v_skip = !0;
	}
	track(e) {
		if (!I || !on || I === this.computed) return;
		let t = this.activeLink;
		if (t === void 0 || t.sub !== I) t = this.activeLink = new fn(I, this), I.deps ? (t.prevDep = I.depsTail, I.depsTail.nextDep = t, I.depsTail = t) : I.deps = I.depsTail = t, mn(t);
		else if (t.version === -1 && (t.version = this.version, t.nextDep)) {
			let e = t.nextDep;
			e.prevDep = t.prevDep, t.prevDep && (t.prevDep.nextDep = e), t.prevDep = I.depsTail, t.nextDep = void 0, I.depsTail.nextDep = t, I.depsTail = t, I.deps === t && (I.deps = e);
		}
		return t;
	}
	trigger(e) {
		this.version++, dn++, this.notify(e);
	}
	notify(e) {
		ht();
		try {
			for (let e = this.subs; e; e = e.prevSub) e.sub.notify() && e.sub.dep.notify();
		} finally {
			gt();
		}
	}
};
function mn(e) {
	if (e.dep.sc++, e.sub.flags & 4) {
		let t = e.dep.computed;
		if (t && !e.dep.subs) {
			t.flags |= 20;
			for (let e = t.deps; e; e = e.nextDep) mn(e);
		}
		let n = e.dep.subs;
		n !== e && (e.prevSub = n, n && (n.nextSub = e)), e.dep.subs = e;
	}
}
var hn = /* @__PURE__ */ new WeakMap(), gn = /* @__PURE__ */ Symbol(""), _n = /* @__PURE__ */ Symbol(""), er = /* @__PURE__ */ Symbol("");
function L(e, t, n) {
	if (on && I) {
		let t = hn.get(e);
		t || hn.set(e, t = /* @__PURE__ */ new Map());
		let r = t.get(n);
		r || (t.set(n, r = new pn()), r.map = t, r.key = n), r.track();
	}
}
function tr(e, t, n, r, i, a) {
	let o = hn.get(e);
	if (!o) {
		dn++;
		return;
	}
	let s = (e) => {
		e && e.trigger();
	};
	if (ht(), t === "clear") o.forEach(s);
	else {
		let i = d(e), a = i && C(n);
		if (i && n === "length") {
			let e = Number(r);
			o.forEach((t, n) => {
				(n === "length" || n === er || !_(n) && n >= e) && s(t);
			});
		} else switch ((n !== void 0 || o.has(void 0)) && s(o.get(n)), a && s(o.get(er)), t) {
			case "add":
				i ? a && s(o.get("length")) : (s(o.get(gn)), f(e) && s(o.get(_n)));
				break;
			case "delete":
				i || (s(o.get(gn)), f(e) && s(o.get(_n)));
				break;
			case "set": f(e) && s(o.get(gn));
		}
	}
	gt();
}
function nr(e) {
	let t = /* @__PURE__ */ z(e);
	return t === e || (L(t, "iterate", er), /* @__PURE__ */ R(e)) ? t : /* @__PURE__ */ ta(e) ? /* @__PURE__ */ ea(e) ? t.map((e) => ia(ra(e))) : t.map(ia) : t.map(ra);
}
function rr(e) {
	return L(e = /* @__PURE__ */ z(e), "iterate", er), e;
}
function ir(e, t) {
	return /* @__PURE__ */ ta(e) ? ia(/* @__PURE__ */ ea(e) ? ra(t) : t) : ra(t);
}
var ar = {
	__proto__: null,
	[Symbol.iterator]() {
		return or(this, Symbol.iterator, (e) => ir(this, e));
	},
	concat(...e) {
		return nr(this).concat(...e.map((e) => d(e) ? nr(e) : e));
	},
	entries() {
		return or(this, "entries", (e) => (e[1] = ir(this, e[1]), e));
	},
	every(e, t) {
		return lr(this, "every", e, t, void 0, arguments);
	},
	filter(e, t) {
		return lr(this, "filter", e, t, (e) => e.map((e) => ir(this, e)), arguments);
	},
	find(e, t) {
		return lr(this, "find", e, t, (e) => ir(this, e), arguments);
	},
	findIndex(e, t) {
		return lr(this, "findIndex", e, t, void 0, arguments);
	},
	findLast(e, t) {
		return lr(this, "findLast", e, t, (e) => ir(this, e), arguments);
	},
	findLastIndex(e, t) {
		return lr(this, "findLastIndex", e, t, void 0, arguments);
	},
	forEach(e, t) {
		return lr(this, "forEach", e, t, void 0, arguments);
	},
	includes(...e) {
		return dr(this, "includes", e);
	},
	indexOf(...e) {
		return dr(this, "indexOf", e);
	},
	join(e) {
		return nr(this).join(e);
	},
	lastIndexOf(...e) {
		return dr(this, "lastIndexOf", e);
	},
	map(e, t) {
		return lr(this, "map", e, t, void 0, arguments);
	},
	pop() {
		return fr(this, "pop");
	},
	push(...e) {
		return fr(this, "push", e);
	},
	reduce(e, ...t) {
		return ur(this, "reduce", e, t);
	},
	reduceRight(e, ...t) {
		return ur(this, "reduceRight", e, t);
	},
	shift() {
		return fr(this, "shift");
	},
	some(e, t) {
		return lr(this, "some", e, t, void 0, arguments);
	},
	splice(...e) {
		return fr(this, "splice", e);
	},
	toReversed() {
		return nr(this).toReversed();
	},
	toSorted(e) {
		return nr(this).toSorted(e);
	},
	toSpliced(...e) {
		return nr(this).toSpliced(...e);
	},
	unshift(...e) {
		return fr(this, "unshift", e);
	},
	values() {
		return or(this, "values", (e) => ir(this, e));
	}
};
function or(e, t, n) {
	let r = rr(e), i = r[t], a = i.call(r);
	if (r !== e && !/* @__PURE__ */ R(e)) {
		if (a[Symbol.toStringTag] === "Array Iterator") {
			let e = Object.create(Object.getPrototypeOf(a));
			return e.next = () => sr(a.next(), n), i !== cr[t] && Object.defineProperties(e, {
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
		a._next = a.next, a.next = () => sr(a._next(), n);
	}
	return a;
}
function sr(e, t) {
	return e.done || (e.value = t(e.value)), e;
}
var cr = Array.prototype;
function lr(e, t, n, r, i, a) {
	let o = rr(e), s = o !== e && !/* @__PURE__ */ R(e), c = o[t];
	if (c !== cr[t]) {
		let t = c.apply(e, a);
		return s ? ra(t) : t;
	}
	let l = n;
	o !== e && (s ? l = function(t, r) {
		return n.call(this, ir(e, t), r, e);
	} : n.length > 2 && (l = function(t, r) {
		return n.call(this, t, r, e);
	}));
	let u = c.call(o, l, r);
	return s && i ? i(u) : u;
}
function ur(e, t, n, r) {
	let i = rr(e), a = i !== e && !/* @__PURE__ */ R(e), o = n, s = !1;
	i !== e && (a ? (s = r.length === 0, o = function(t, r, i) {
		return s && (s = !1, t = ir(e, t)), n.call(this, t, ir(e, r), i, e);
	}) : n.length > 3 && (o = function(t, r, i) {
		return n.call(this, t, r, i, e);
	}));
	let c = i[t](o, ...r);
	return s ? ir(e, c) : c;
}
function dr(e, t, n) {
	let r = /* @__PURE__ */ z(e);
	L(r, "iterate", er);
	let i = r[t](...n);
	return (i === -1 || i === !1) && /* @__PURE__ */ na(n[0]) ? (n[0] = /* @__PURE__ */ z(n[0]), r[t](...n)) : i;
}
function fr(e, t, n = []) {
	cn(), ht();
	let r = (/* @__PURE__ */ z(e))[t].apply(e, n);
	return gt(), ln(), r;
}
var pr = /* @__PURE__ */ e("__proto__,__v_isRef,__isVue"), mr = /* @__PURE__ */ new Set(/* @__PURE__ */ Object.getOwnPropertyNames(Symbol).filter((e) => e !== "arguments" && e !== "caller").map((e) => Symbol[e]).filter(_));
function hr(e) {
	_(e) || (e = String(e));
	let t = /* @__PURE__ */ z(this);
	return L(t, "has", e), t.hasOwnProperty(e);
}
var gr = class {
	constructor(e = !1, t = !1) {
		this._isReadonly = e, this._isShallow = t;
	}
	get(e, t, n) {
		if (t === "__v_skip") return e.__v_skip;
		let r = this._isReadonly, i = this._isShallow;
		if (t === "__v_isReactive") return !r;
		if (t === "__v_isReadonly") return r;
		if (t === "__v_isShallow") return i;
		if (t === "__v_raw") return n === (r ? i ? mi : pi : i ? fi : di).get(e) || Object.getPrototypeOf(e) === Object.getPrototypeOf(n) ? e : void 0;
		let a = d(e);
		if (!r) {
			let e;
			if (a && (e = ar[t])) return e;
			if (t === "hasOwnProperty") return hr;
		}
		let o = Reflect.get(e, t, /* @__PURE__ */ B(e) ? e : n);
		if ((_(t) ? mr.has(t) : pr(t)) || (r || L(e, "get", t), i)) return o;
		if (/* @__PURE__ */ B(o)) {
			let e = a && C(t) ? o : o.value;
			return r && v(e) ? /* @__PURE__ */ gi(e) : e;
		}
		return v(o) ? r ? /* @__PURE__ */ gi(o) : /* @__PURE__ */ hi(o) : o;
	}
}, _r = class extends gr {
	constructor(e = !1) {
		super(!1, e);
	}
	set(e, t, n, r) {
		let i = e[t], a = d(e) && C(t);
		if (!this._isShallow) {
			let e = /* @__PURE__ */ ta(i);
			if (!/* @__PURE__ */ R(n) && !/* @__PURE__ */ ta(n) && (i = /* @__PURE__ */ z(i), n = /* @__PURE__ */ z(n)), !a && /* @__PURE__ */ B(i) && !/* @__PURE__ */ B(n)) return e || (i.value = n), !0;
		}
		let o = a ? Number(t) < e.length : u(e, t), s = Reflect.set(e, t, n, /* @__PURE__ */ B(e) ? e : r);
		return e === /* @__PURE__ */ z(r) && s && (o ? O(n, i) && tr(e, "set", t, n, i) : tr(e, "add", t, n)), s;
	}
	deleteProperty(e, t) {
		let n = u(e, t), r = e[t], i = Reflect.deleteProperty(e, t);
		return i && n && tr(e, "delete", t, void 0, r), i;
	}
	has(e, t) {
		let n = Reflect.has(e, t);
		return _(t) && mr.has(t) || L(e, "has", t), n;
	}
	ownKeys(e) {
		return L(e, "iterate", d(e) ? "length" : gn), Reflect.ownKeys(e);
	}
}, ei = class extends gr {
	constructor(e = !1) {
		super(!0, e);
	}
	set(e, t) {
		return !0;
	}
	deleteProperty(e, t) {
		return !0;
	}
}, ti = /* @__PURE__ */ new _r(), ni = /* @__PURE__ */ new ei(), ri = /* @__PURE__ */ new _r(!0), ii = (e) => e, ai = (e) => Reflect.getPrototypeOf(e);
function oi(e) {
	return function(...t) {
		return e === "delete" ? !1 : e === "clear" ? void 0 : this;
	};
}
function si(e, t) {
	let n = function(e, t) {
		let n = {
			get(n) {
				let r = this.__v_raw, i = /* @__PURE__ */ z(r), a = /* @__PURE__ */ z(n);
				e || (O(n, a) && L(i, "get", n), L(i, "get", a));
				let { has: o } = ai(i), s = t ? ii : e ? ia : ra;
				if (o.call(i, n)) return s(r.get(n));
				if (o.call(i, a)) return s(r.get(a));
				r !== i && r.get(n);
			},
			get size() {
				let t = this.__v_raw;
				return !e && L(/* @__PURE__ */ z(t), "iterate", gn), t.size;
			},
			has(t) {
				let n = this.__v_raw, r = /* @__PURE__ */ z(n), i = /* @__PURE__ */ z(t);
				return e || (O(t, i) && L(r, "has", t), L(r, "has", i)), t === i ? n.has(t) : n.has(t) || n.has(i);
			},
			forEach(n, r) {
				let i = this, a = i.__v_raw, o = /* @__PURE__ */ z(a), s = t ? ii : e ? ia : ra;
				return !e && L(o, "iterate", gn), a.forEach((e, t) => n.call(r, s(e), s(t), i));
			}
		};
		return s(n, e ? {
			add: oi("add"),
			set: oi("set"),
			delete: oi("delete"),
			clear: oi("clear")
		} : {
			add(e) {
				let n = /* @__PURE__ */ z(this), r = ai(n), i = /* @__PURE__ */ z(e), a = !t && !/* @__PURE__ */ R(e) && !/* @__PURE__ */ ta(e) ? i : e;
				return r.has.call(n, a) || O(e, a) && r.has.call(n, e) || O(i, a) && r.has.call(n, i) || (n.add(a), tr(n, "add", a, a)), this;
			},
			set(e, n) {
				t || /* @__PURE__ */ R(n) || /* @__PURE__ */ ta(n) || (n = /* @__PURE__ */ z(n));
				let r = /* @__PURE__ */ z(this), { has: i, get: a } = ai(r), o = i.call(r, e);
				o ||= (e = /* @__PURE__ */ z(e), i.call(r, e));
				let s = a.call(r, e);
				return r.set(e, n), o ? O(n, s) && tr(r, "set", e, n, s) : tr(r, "add", e, n), this;
			},
			delete(e) {
				let t = /* @__PURE__ */ z(this), { has: n, get: r } = ai(t), i = n.call(t, e);
				i ||= (e = /* @__PURE__ */ z(e), n.call(t, e));
				let a = r ? r.call(t, e) : void 0, o = t.delete(e);
				return i && tr(t, "delete", e, void 0, a), o;
			},
			clear() {
				let e = /* @__PURE__ */ z(this), t = e.size !== 0, n = e.clear();
				return t && tr(e, "clear", void 0, void 0, void 0), n;
			}
		}), [
			"keys",
			"values",
			"entries",
			Symbol.iterator
		].forEach((r) => {
			n[r] = function(e, t, n) {
				return function(...r) {
					let i = this.__v_raw, a = /* @__PURE__ */ z(i), o = f(a), c = e === "entries" || e === Symbol.iterator && o, l = e === "keys" && o, u = i[e](...r), d = n ? ii : t ? ia : ra;
					return !t && L(a, "iterate", l ? _n : gn), s(Object.create(u), { next() {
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
var ci = { get: /* @__PURE__ */ si(!1, !1) }, li = { get: /* @__PURE__ */ si(!1, !0) }, ui = { get: /* @__PURE__ */ si(!0, !1) }, di = /* @__PURE__ */ new WeakMap(), fi = /* @__PURE__ */ new WeakMap(), pi = /* @__PURE__ */ new WeakMap(), mi = /* @__PURE__ */ new WeakMap();
// @__NO_SIDE_EFFECTS__
function hi(e) {
	return /* @__PURE__ */ ta(e) ? e : _i(e, !1, ti, ci, di);
}
// @__NO_SIDE_EFFECTS__
function gi(e) {
	return _i(e, !0, ni, ui, pi);
}
function _i(e, t, n, r, i) {
	if (!v(e) || e.__v_raw && !(t && e.__v_isReactive) || e.__v_skip || !Object.isExtensible(e)) return e;
	let a = i.get(e);
	if (a) return a;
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
	}(S(e));
	if (o === 0) return e;
	let s = new Proxy(e, o === 2 ? r : n);
	return i.set(e, s), s;
}
// @__NO_SIDE_EFFECTS__
function ea(e) {
	return /* @__PURE__ */ ta(e) ? /* @__PURE__ */ ea(e.__v_raw) : !!(e && e.__v_isReactive);
}
// @__NO_SIDE_EFFECTS__
function ta(e) {
	return !!(e && e.__v_isReadonly);
}
// @__NO_SIDE_EFFECTS__
function R(e) {
	return !!(e && e.__v_isShallow);
}
// @__NO_SIDE_EFFECTS__
function na(e) {
	return e ? !!e.__v_raw : !1;
}
// @__NO_SIDE_EFFECTS__
function z(e) {
	let t = e && e.__v_raw;
	return t ? /* @__PURE__ */ z(t) : e;
}
var ra = (e) => v(e) ? /* @__PURE__ */ hi(e) : e, ia = (e) => v(e) ? /* @__PURE__ */ gi(e) : e;
// @__NO_SIDE_EFFECTS__
function B(e) {
	return e ? e.__v_isRef === !0 : !1;
}
// @__NO_SIDE_EFFECTS__
function aa(e) {
	return /* @__PURE__ */ B(e) ? e : new oa(e, !1);
}
var oa = class {
	constructor(e, t) {
		this.dep = new pn(), this.__v_isRef = !0, this.__v_isShallow = !1, this._rawValue = t ? e : /* @__PURE__ */ z(e), this._value = t ? e : ra(e), this.__v_isShallow = t;
	}
	get value() {
		return this.dep.track(), this._value;
	}
	set value(e) {
		let t = this._rawValue, n = this.__v_isShallow || /* @__PURE__ */ R(e) || /* @__PURE__ */ ta(e);
		e = n ? e : /* @__PURE__ */ z(e), O(e, t) && (this._rawValue = e, this._value = n ? e : ra(e), this.dep.trigger());
	}
};
function sa(e) {
	e.dep && e.dep.trigger();
}
function ca(e) {
	return /* @__PURE__ */ B(e) ? e.value : e;
}
function la(e) {
	return h(e) ? e() : ca(e);
}
var ua = {
	get: (e, t, n) => t === "__v_raw" ? e : ca(Reflect.get(e, t, n)),
	set: (e, t, n, r) => {
		let i = e[t];
		return /* @__PURE__ */ B(i) && !/* @__PURE__ */ B(n) ? (i.value = n, !0) : Reflect.set(e, t, n, r);
	}
};
function da(e) {
	return /* @__PURE__ */ ea(e) ? e : new Proxy(e, ua);
}
var fa = class {
	constructor(e) {
		this.__v_isRef = !0, this._value = void 0;
		let t = this.dep = new pn(), { get: n, set: r } = e(t.track.bind(t), t.trigger.bind(t));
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
function pa(e) {
	let t = d(e) ? Array(e.length) : {};
	for (let n in e) t[n] = _a(e, n);
	return t;
}
var ma = class {
	constructor(e, t, n) {
		this._object = e, this._defaultValue = n, this.__v_isRef = !0, this._value = void 0, this._key = _(t) ? t : String(t), this._raw = /* @__PURE__ */ z(e);
		let r = !0, i = e;
		if (!d(e) || _(this._key) || !C(this._key)) do
			r = !/* @__PURE__ */ na(i) || /* @__PURE__ */ R(i);
		while (r && (i = i.__v_raw));
		this._shallow = r;
	}
	get value() {
		let e = this._object[this._key];
		return this._shallow && (e = ca(e)), this._value = e === void 0 ? this._defaultValue : e;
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
			let n = hn.get(e);
			return n && n.get(t);
		}(this._raw, this._key);
	}
}, ha = class {
	constructor(e) {
		this._getter = e, this.__v_isRef = !0, this.__v_isReadonly = !0, this._value = void 0;
	}
	get value() {
		return this._value = this._getter();
	}
};
// @__NO_SIDE_EFFECTS__
function ga(e, t, n) {
	return /* @__PURE__ */ B(e) ? e : h(e) ? new ha(e) : v(e) && arguments.length > 1 ? _a(e, t, n) : /* @__PURE__ */ aa(e);
}
function _a(e, t, n) {
	return new ma(e, t, n);
}
var eo = class {
	constructor(e, t, n) {
		this.fn = e, this.setter = t, this._value = void 0, this.dep = new pn(this), this.__v_isRef = !0, this.deps = void 0, this.depsTail = void 0, this.flags = 16, this.globalVersion = dn - 1, this.next = void 0, this.effect = this, this.__v_isReadonly = !t, this.isSSR = n;
	}
	notify() {
		if (this.flags |= 16, !(this.flags & 8) && I !== this) return mt(this, !0), !0;
	}
	get value() {
		let e = this.dep.track();
		return nn(this), e && (e.version = this.dep.version), this._value;
	}
	set value(e) {
		this.setter && this.setter(e);
	}
};
// @__NO_SIDE_EFFECTS__
function to(e, t, n = !1) {
	let r, i;
	return h(e) ? r = e : (r = e.get, i = e.set), new eo(r, i, n);
}
var no = {}, ro = /* @__PURE__ */ new WeakMap(), io = void 0;
function ao(e, t = !1, n = io) {
	if (n) {
		let t = ro.get(n);
		t || ro.set(n, t = []), t.push(e);
	}
}
function oo(e, t, n = T) {
	let { immediate: r, deep: i, once: a, scheduler: o, augmentJob: s, call: l } = n, u = (e) => i ? e : /* @__PURE__ */ R(e) || i === !1 || i === 0 ? so(e, 1) : so(e), f, p, m, g, _ = !1, v = !1;
	if (/* @__PURE__ */ B(e) ? (p = () => e.value, _ = /* @__PURE__ */ R(e)) : /* @__PURE__ */ ea(e) ? (p = () => u(e), _ = !0) : d(e) ? (v = !0, _ = e.some((e) => /* @__PURE__ */ ea(e) || /* @__PURE__ */ R(e)), p = () => e.map((e) => {
		if (/* @__PURE__ */ B(e)) return e.value;
		if (/* @__PURE__ */ ea(e)) return u(e);
		if (h(e)) return l ? l(e, 2) : e();
	})) : p = h(e) ? t ? l ? () => l(e, 2) : e : () => {
		if (m) {
			cn();
			try {
				m();
			} finally {
				ln();
			}
		}
		let t = io;
		io = f;
		try {
			return l ? l(e, 3, [g]) : e(g);
		} finally {
			io = t;
		}
	} : N, t && i) {
		let e = p, t = i === !0 ? 1e400 : i;
		p = () => so(e(), t);
	}
	let y = F, b = () => {
		f.stop(), y && y.active && c(y.effects, f);
	};
	if (a && t) {
		let e = t;
		t = (...t) => {
			try {
				return e(...t);
			} finally {
				b();
			}
		};
	}
	let x = v ? Array(e.length).fill(no) : no, S = (e) => {
		if (f.flags & 1 && (f.dirty || e)) {
			if (t) {
				let n = f.run();
				if (e || i || _ || (v ? n.some((e, t) => O(e, x[t])) : O(n, x))) {
					let e = io;
					cn();
					try {
						m && m(), io = f;
						let e = [
							n,
							x === no ? void 0 : v && x[0] === no ? [] : x,
							g
						];
						x = n, l ? l(t, 3, e) : t(...e);
					} finally {
						io = e, ln();
					}
				}
			} else f.run();
		}
	};
	return s && s(S), f = new ut(p), f.scheduler = o ? () => o(S, !1) : S, g = (e) => ao(e, !1, f), m = f.onStop = () => {
		let e = ro.get(f);
		if (e) {
			if (l) l(e, 4);
			else for (let t of e) t();
			ro.delete(f);
		}
	}, t ? r ? S(!0) : x = f.run() : o ? o(S.bind(null, !0), !0) : f.run(), b.pause = f.pause.bind(f), b.resume = f.resume.bind(f), b.stop = b, b;
}
function so(e, t = 1e400, n) {
	if (t <= 0 || !v(e) || e.__v_skip || ((n ||= /* @__PURE__ */ new Map()).get(e) || 0) >= t) return e;
	if (n.set(e, t), t--, /* @__PURE__ */ B(e)) so(e.value, t, n);
	else if (d(e)) for (let r = 0; r < e.length; r++) so(e[r], t, n);
	else if (p(e) || f(e)) e.forEach((e) => {
		so(e, t, n);
	});
	else if (ee(e)) {
		for (let r in e) so(e[r], t, n);
		for (let r of Object.getOwnPropertySymbols(e)) Object.prototype.propertyIsEnumerable.call(e, r) && so(e[r], t, n);
	}
	return e;
}
// node_modules/@vue/runtime-core/dist/runtime-core.esm-bundler.js
function co(e, t, n, r) {
	try {
		return r ? e(...r) : e();
	} catch (e) {
		uo(e, t, n);
	}
}
function lo(e, t, n, r) {
	if (h(e)) {
		let i = co(e, t, n, r);
		return i && y(i) && i.catch((e) => {
			uo(e, t, n, void 0, !0);
		}), i;
	}
	if (d(e)) {
		let i = [];
		for (let a = 0; a < e.length; a++) i.push(lo(e[a], t, n, r));
		return i;
	}
}
function uo(e, t, n, r = !0, i = !1) {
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
			cn(), co(o, null, 10, [
				e,
				a,
				s
			]), ln();
			return;
		}
	}
	fo(e, n, a, r, s);
}
function fo(e, t, n, r = !0, i = !1) {
	if (i) throw e;
	console.error(e);
}
var V = [], po = -1, mo = [], ho = null, go = 0, _o = /* @__PURE__ */ Promise.resolve(), es = null;
function ts(e) {
	let t = es || _o;
	return e ? t.then(this ? e.bind(this) : e) : t;
}
function ns(e) {
	if (!(e.flags & 1)) {
		let t = ss(e), n = V[V.length - 1];
		!n || !(e.flags & 2) && t >= ss(n) ? V.push(e) : V.splice(function(e) {
			let t = po + 1, n = V.length;
			for (; t < n;) {
				let r = t + n >>> 1, i = V[r], a = ss(i);
				a < e || a === e && i.flags & 2 ? t = r + 1 : n = r;
			}
			return t;
		}(t), 0, e), e.flags |= 1, rs();
	}
}
function rs() {
	es ||= _o.then(cs);
}
function is(e, t, n, r = po + 1) {
	for (; r < V.length; r++) {
		let n = V[r];
		if (n && n.flags & 2) {
			if (e && n.id !== e.uid || t !== void 0 && !(n.id >= t)) continue;
			V.splice(r, 1), r = e ? r - 1 : po, n.flags & 4 && (n.flags &= -2), n(), n.flags & 4 || (n.flags &= -2);
		}
	}
}
function as(e, t, n = 0) {
	if (mo.length) {
		let e = mo, r = 0;
		if (t) {
			e = [];
			for (let i = 0; i < mo.length; i++) {
				let a = mo[i];
				(a.i === void 0 ? t.has(a) : !a.i || a.i.uid < n) ? mo[r++] = a : e.push(a);
			}
		}
		let i = [...new Set(e)].sort((e, t) => ss(e) - ss(t));
		if (mo.length = r, ho) {
			for (let e = 0; e < i.length; e++) ho.push(i[e]);
			return;
		}
		for (ho = i, go = 0; go < ho.length; go++) {
			let e = ho[go];
			e.flags & 4 && (e.flags &= -2), e.flags & 8 || e(), e.flags &= -2;
		}
		ho = null, go = 0;
	}
}
var os = !1, ss = (e) => e.id == null ? e.flags & 2 ? -1 : 1e400 : e.id;
function cs(e) {
	try {
		for (po = 0; po < V.length; po++) {
			let e = V[po];
			e && !(e.flags & 8) && (e.flags & 4 && (e.flags &= -2), co(e, e.i, e.i ? 15 : 14), e.flags & 4 || (e.flags &= -2));
		}
	} finally {
		for (; po < V.length; po++) {
			let e = V[po];
			e && (e.flags &= -2);
		}
		po = -1, V.length = 0, as(e), es = null, (V.length || mo.length) && cs(e);
	}
}
var H = null, ls = null;
function us(e) {
	let t = H;
	return H = e, ls = e && e.type.__scopeId || null, t;
}
function ds(e, t = H, n) {
	if (!t || e._n) return e;
	let r = (...n) => {
		r._d && _p(-1);
		let i = us(t), a = pp.length, o;
		try {
			o = e(...n);
		} finally {
			for (let e = pp.length; e > a; e--) hp();
			us(i), r._d && _p(1);
		}
		return o;
	};
	return r._n = !0, r._c = !0, r._d = !0, r;
}
function fs(e, t) {
	if (H === null) return e;
	let n = ph(H), r = e.dirs ||= [];
	for (let e = 0; e < t.length; e++) {
		let [i, a, o, s = T] = t[e];
		i && (h(i) && (i = {
			mounted: i,
			updated: i
		}), i.deep && so(a), r.push({
			dir: i,
			instance: n,
			value: a,
			oldValue: void 0,
			arg: o,
			modifiers: s
		}));
	}
	return e;
}
function ps(e, t, n, r) {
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
		u && (cn(), lo(u, n, 8, [
			e.el,
			l,
			i,
			t
		]), ln());
	}
}
function ms(e, t) {
	if (Y) {
		let n = Y.provides, r = Y.parent && Y.parent.provides;
		r === n && (n = Y.provides = Object.create(r)), n[e] = t;
	}
}
function hs(e, t, n = !1) {
	let r = th();
	if (r || od) {
		let i = od ? od._context.provides : r ? r.parent == null || r.ce ? r.vnode.appContext && r.vnode.appContext.provides : r.parent.provides : void 0;
		if (i && e in i) return i[e];
		if (arguments.length > 1) return n && h(t) ? t.call(r && r.proxy) : t;
	}
}
var gs = /* @__PURE__ */ Symbol.for("v-scx"), _s = () => hs(gs);
function ec(e, t, n) {
	return tc(e, t, n);
}
function tc(e, t, n = T) {
	let { immediate: r, deep: i, flush: a, once: o } = n, c = s({}, n), l = t && r || !t && a !== "post", u;
	if (sh) {
		if (a === "sync") {
			let e = _s();
			u = e.__watcherHandles ||= [];
		} else if (!l) {
			let e = () => {};
			return e.stop = N, e.resume = N, e.pause = N, e;
		}
	}
	let d = Y;
	c.call = (e, t, n) => lo(e, d, t, n);
	let f = !1;
	a === "post" ? c.scheduler = (e) => {
		e.i = d, W(e, d && d.suspense);
	} : a !== "sync" && (f = !0, c.scheduler = (e, t) => {
		t ? e() : ns(e);
	}), c.augmentJob = (e) => {
		t && (e.flags |= 4), f && (e.flags |= 2, d && (e.id = d.uid, e.i = d));
	};
	let p = oo(e, t, c);
	return sh && (u ? u.push(p) : l && p()), p;
}
function nc(e, t, n) {
	let r = this.proxy, i = g(e) ? e.includes(".") ? rc(r, e) : () => r[e] : e.bind(r, r), a;
	h(t) ? a = t : (a = t.handler, n = t);
	let o = ih(this), s = tc(i, a.bind(r), n);
	return o(), s;
}
function rc(e, t) {
	let n = t.split(".");
	return () => {
		let t = e;
		for (let e = 0; e < n.length && t; e++) t = t[n[e]];
		return t;
	};
}
var ic = /* @__PURE__ */ Symbol("_vte"), ac = (e) => e.__isTeleport, oc = /* @__PURE__ */ Symbol("_leaveCb");
function sc(e) {
	if (!nl(e)) return ac(e.type) && e.children ? function(e) {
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
function cc(e, t) {
	if (e.shapeFlag & 6 && e.component) {
		e.transition = t;
		let n = e.component.subTree;
		cc(ac(n.type) && sc(n) || n, t);
	} else if (e.shapeFlag & 128) {
		let n = e.suspense;
		if (n) {
			let e = n.isHydrating ? n.pendingBranch : n.activeBranch;
			e && cc(e, t.clone(e));
		} else e.ssContent.transition = t.clone(e.ssContent), e.ssFallback.transition = t.clone(e.ssFallback);
	} else if (e.transition = t, e.type === G && d(e.children)) {
		let n = md(e.children, !1);
		n && cc(n, t);
	}
}
function lc(e) {
	if (e.component) return lc(e.component.subTree);
	if (e.type === G) {
		let t = d(e.children) && md(e.children, !1);
		return t ? lc(t) : void 0;
	}
	if (e.type !== K) return e;
}
// @__NO_SIDE_EFFECTS__
function uc(e, t) {
	return h(e) ? /* @__PURE__ */ s({ name: e.name }, t, { setup: e }) : e;
}
function dc(e) {
	e.ids = [
		e.ids[0] + e.ids[2]++ + "-",
		0,
		0
	];
}
function fc(e, t) {
	let n;
	return !!((n = Object.getOwnPropertyDescriptor(e, t)) && !n.configurable);
}
var pc = /* @__PURE__ */ new WeakMap();
function mc(e, t, n, r, a = !1) {
	if (d(e)) {
		e.forEach((e, i) => mc(e, t && (d(t) ? t[i] : t), n, r, a));
		return;
	}
	if (_c(r) && !a) {
		r.shapeFlag & 512 && r.type.__asyncResolved && r.component.subTree.component && mc(e, t, n, r.component.subTree);
		return;
	}
	let o = r.shapeFlag & 4 ? ph(r.component) : r.el, s = a ? null : o, { i: l, r: f } = e, p = t && t.r, m = l.refs === T ? l.refs = {} : l.refs, _ = l.setupState, v = /* @__PURE__ */ z(_), y = _ === T ? i : (e) => !fc(m, e) && u(v, e), b = (e, t) => !(t && fc(m, t));
	if (p != null && p !== f && (hc(t), g(p) ? (m[p] = null, y(p) && (_[p] = null)) : /* @__PURE__ */ B(p) && (b(p, t.k) && (p.value = null), t.k && (m[t.k] = null))), h(f)) co(f, l, 12, [s, m]);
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
					i(), pc.delete(e);
				};
				t.id = -1, pc.set(e, t), W(t, n);
			} else hc(e), i();
		}
	}
}
function hc(e) {
	let t = pc.get(e);
	t && (t.flags |= 8, pc.delete(e));
}
var gc = (e) => e.nodeType === 8;
ue().requestIdleCallback, ue().cancelIdleCallback;
var _c = (e) => !!e.type.__asyncLoader;
// @__NO_SIDE_EFFECTS__
function el(e) {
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
	return /* @__PURE__ */ uc({
		name: "AsyncComponentWrapper",
		__asyncLoader: f,
		__asyncHydrate(e, t, n) {
			let r = e.isConnected, i = !1;
			(t.bu ||= []).push(() => i = !0);
			let o = () => {
				i || !e.parentNode || r && !e.isConnected || n();
			}, s = a ? () => {
				let n = a(o, (t) => function(e, t) {
					if (gc(e) && e.data === "[") {
						let n = 1, r = e.nextSibling;
						for (; r;) {
							if (r.nodeType === 1) {
								if (t(r) === !1) break;
							} else if (gc(r)) {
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
			if (dc(e), u) return () => tl(u, e);
			let t = (t) => {
				l = null, uo(t, e, 13, !r, !0);
			};
			if (s && e.suspense || sh) return f().then((t) => () => tl(t, e)).catch((e) => (t(e), () => r ? J(r, { error: e }) : null));
			let a = /* @__PURE__ */ aa(!1), c = /* @__PURE__ */ aa(), d = /* @__PURE__ */ aa(!!i), p, m;
			return ct(() => {
				p != null && clearTimeout(p), m != null && clearTimeout(m);
			}), i && (m = setTimeout(() => {
				e.isUnmounted || (d.value = !1);
			}, i)), o != null && (p = setTimeout(() => {
				if (!e.isUnmounted && !a.value && !c.value) {
					let e = /* @__PURE__ */ Error(`Async component timed out after ${o}ms.`);
					t(e), c.value = e;
				}
			}, o)), f().then(() => {
				e.isUnmounted || (a.value = !0, e.parent && nl(e.parent.vnode) && e.parent.update());
			}).catch((n) => {
				e.isUnmounted ? l = null : (t(n), c.value = n);
			}), () => {
				if (a.value && u) return tl(u, e);
				if (c.value && r) return J(r, { error: c.value });
				if (n && !d.value) return tl(n, e);
			};
		}
	});
}
function tl(e, t) {
	let { ref: n, props: r, children: i, ce: a } = t.vnode, o = J(e, r, i);
	return o.ref = n, o.ce = a, delete t.vnode.ce, o;
}
var nl = (e) => e.type.__isKeepAlive;
function rl(e, t) {
	al(e, "a", t);
}
function il(e, t) {
	al(e, "da", t);
}
function al(e, t, n = Y) {
	let r = e.__wdc ||= () => {
		let t = n;
		for (; t;) {
			if (t.isDeactivated) return;
			t = t.parent;
		}
		return e();
	};
	if (sl(t, r, n), n) {
		let e = n.parent;
		for (; e && e.parent;) nl(e.parent.vnode) && ol(r, t, n, e), e = e.parent;
	}
}
function ol(e, t, n, r) {
	let i = sl(t, e, r, !0), a = sl("um", () => c(r[t], i), n);
	a.flags = 16;
}
function sl(e, t, n = Y, r = !1) {
	if (n) {
		let i = n[e] || (n[e] = []), a = t.__weh ||= (...r) => {
			cn();
			let i = ih(n), a = lo(t, n, e, r);
			return i(), ln(), a;
		};
		return r ? i.unshift(a) : i.push(a), a;
	}
}
var cl = (e) => (t, n = Y) => {
	sh && e !== "sp" || sl(e, (...e) => t(...e), n);
}, ll = cl("bm"), ul = cl("m"), dl = cl("bu"), fl = cl("u"), pl = cl("bum"), ml = cl("um"), hl = cl("sp"), gl = cl("rtg"), _l = cl("rtc");
function eu(e, t = Y) {
	sl("ec", e, t);
}
var tu = /* @__PURE__ */ Symbol.for("v-ndc");
function nu(e, t, n, r) {
	let i, a = n && n[r], o = d(e);
	if (o || g(e)) {
		let n = o && /* @__PURE__ */ ea(e), r = !1, s = !1;
		n && (r = !/* @__PURE__ */ R(e), s = /* @__PURE__ */ ta(e), e = rr(e)), i = Array(e.length);
		for (let n = 0, o = e.length; n < o; n++) i[n] = t(r ? s ? ia(ra(e[n])) : ra(e[n]) : e[n], n, void 0, a && a[n]);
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
function ru(e, t, n, r, i, a) {
	if (n ??= {}, H.ce || H.parent && _c(H.parent) && H.parent.ce) {
		let e = a != null && n.key == null ? s({}, n, { key: a }) : n, i = Object.keys(e).length > 0;
		return t !== "default" && (e.name = t), mp(), nm(G, null, [J("slot", e, r && r())], i ? -2 : 64);
	}
	let o = e[t];
	o && o._c && (o._d = !1);
	let c = pp.length, l;
	mp();
	try {
		let i = o && iu(o(n)), s = n.key || a || i && i.key;
		l = nm(G, { key: (s && !_(s) ? s : `_${t}`) + (!i && r ? "_fb" : "") }, i || (r ? r() : []), i && e._ === 1 ? 64 : -2);
	} catch (e) {
		for (let e = pp.length; e > c; e--) hp();
		throw e;
	} finally {
		o && o._c && (o._d = !0);
	}
	return !i && l.scopeId && (l.slotScopeIds = [l.scopeId + "-s"]), l;
}
function iu(e) {
	return e.some((e) => !rm(e) || !(e.type === K || e.type === G && !iu(e.children))) ? e : null;
}
var au = (e) => e ? oh(e) ? ph(e) : au(e.parent) : null, ou = /* @__PURE__ */ s(/* @__PURE__ */ Object.create(null), {
	$: (e) => e,
	$el: (e) => e.vnode.el,
	$data: (e) => e.data,
	$props: (e) => e.props,
	$attrs: (e) => e.attrs,
	$slots: (e) => e.slots,
	$refs: (e) => e.refs,
	$parent: (e) => au(e.parent),
	$root: (e) => au(e.root),
	$host: (e) => e.ce,
	$emit: (e) => e.emit,
	$options: (e) => hu(e),
	$forceUpdate: (e) => e.f ||= () => {
		ns(e.update);
	},
	$nextTick: (e) => e.n ||= ts.bind(e.proxy),
	$watch: (e) => nc.bind(e)
}), su = (e, t) => e !== T && !e.__isScriptSetup && u(e, t), cu = {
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
			else if (su(r, t)) return o[t] = 1, r[t];
			else if (i !== T && u(i, t)) return o[t] = 2, i[t];
			else if (u(a, t)) return o[t] = 3, a[t];
			else if (n !== T && u(n, t)) return o[t] = 4, n[t];
			else uu && (o[t] = 0);
		}
		let l = ou[t], d, f;
		if (l) return t === "$attrs" && L(e.attrs, "get", ""), l(e);
		if ((d = s.__cssModules) && (d = d[t])) return d;
		if (n !== T && u(n, t)) return o[t] = 4, n[t];
		if (f = c.config.globalProperties, u(f, t)) return f[t];
	},
	set({ _: e }, t, n) {
		let { data: r, setupState: i, ctx: a } = e;
		return su(i, t) ? (i[t] = n, !0) : r !== T && u(r, t) ? (r[t] = n, !0) : u(e.props, t) || t[0] === "$" && t.slice(1) in e ? !1 : (a[t] = n, !0);
	},
	has({ _: { data: e, setupState: t, accessCache: n, ctx: r, appContext: i, props: a, type: o } }, s) {
		let c;
		return !!(n[s] || e !== T && s[0] !== "$" && u(e, s) || su(t, s) || u(a, s) || u(r, s) || u(ou, s) || u(i.config.globalProperties, s) || (c = o.__cssModules) && c[s]);
	},
	defineProperty(e, t, n) {
		return n.get == null ? u(n, "value") && this.set(e, t, n.value, null) : e._.accessCache[t] = 0, Reflect.defineProperty(e, t, n);
	}
};
function lu(e) {
	return d(e) ? e.reduce((e, t) => (e[t] = null, e), {}) : e;
}
var uu = !0;
function du(e) {
	let t = hu(e), n = e.proxy, r = e.ctx;
	uu = !1, t.beforeCreate && pu(t.beforeCreate, e, "bc");
	let { data: i, computed: a, methods: o, watch: s, provide: c, inject: l, created: u, beforeMount: f, mounted: p, beforeUpdate: m, updated: g, activated: _, deactivated: y, beforeDestroy: b, beforeUnmount: x, destroyed: S, unmounted: ee, render: C, renderTracked: w, renderTriggered: te, errorCaptured: T, serverPrefetch: ne, expose: re, inheritAttrs: ie, components: E, directives: D, filters: ae } = t;
	if (l && fu(l, r, null), o) for (let e in o) {
		let t = o[e];
		h(t) && (r[e] = t.bind(n));
	}
	if (i) {
		let t = i.call(n, n);
		v(t) && (e.data = /* @__PURE__ */ hi(t));
	}
	if (uu = !0, a) for (let e in a) {
		let t = a[e], i = mh({
			get: h(t) ? t.bind(n, n) : h(t.get) ? t.get.bind(n, n) : N,
			set: !h(t) && h(t.set) ? t.set.bind(n) : N
		});
		Object.defineProperty(r, e, {
			enumerable: !0,
			configurable: !0,
			get: () => i.value,
			set: (e) => i.value = e
		});
	}
	if (s) for (let e in s) mu(s[e], r, n, e);
	if (c) {
		let e = h(c) ? c.call(n) : c;
		Reflect.ownKeys(e).forEach((t) => {
			ms(t, e[t]);
		});
	}
	function O(e, t) {
		d(t) ? t.forEach((t) => e(t.bind(n))) : t && e(t.bind(n));
	}
	if (u && pu(u, e, "c"), O(ll, f), O(ul, p), O(dl, m), O(fl, g), O(rl, _), O(il, y), O(eu, T), O(_l, w), O(gl, te), O(pl, x), O(ml, ee), O(hl, ne), d(re)) {
		if (re.length) {
			let t = e.exposed ||= {};
			re.forEach((e) => {
				Object.defineProperty(t, e, {
					get: () => n[e],
					set: (t) => n[e] = t,
					enumerable: !0
				});
			});
		} else e.exposed ||= {};
	}
	C && e.render === N && (e.render = C), ie != null && (e.inheritAttrs = ie), E && (e.components = E), D && (e.directives = D), ne && dc(e);
}
function fu(e, t, n = N) {
	d(e) && (e = td(e));
	for (let n in e) {
		let r = e[n], i;
		i = v(r) ? "default" in r ? hs(r.from || n, r.default, !0) : hs(r.from || n) : hs(r), /* @__PURE__ */ B(i) ? Object.defineProperty(t, n, {
			enumerable: !0,
			configurable: !0,
			get: () => i.value,
			set: (e) => i.value = e
		}) : t[n] = i;
	}
}
function pu(e, t, n) {
	lo(d(e) ? e.map((e) => e.bind(t.proxy)) : e.bind(t.proxy), t, n);
}
function mu(e, t, n, r) {
	let i = r.includes(".") ? rc(n, r) : () => n[r];
	if (g(e)) {
		let n = t[e];
		h(n) && ec(i, n);
	} else if (h(e)) ec(i, e.bind(n));
	else if (v(e)) {
		if (d(e)) e.forEach((e) => mu(e, t, n, r));
		else {
			let r = h(e.handler) ? e.handler.bind(n) : t[e.handler];
			h(r) && ec(i, r, e);
		}
	}
}
function hu(e) {
	let t = e.type, { mixins: n, extends: r } = t, { mixins: i, optionsCache: a, config: { optionMergeStrategies: o } } = e.appContext, s = a.get(t), c;
	return s ? c = s : !i.length && !n && !r ? c = t : (c = {}, i.length && i.forEach((e) => gu(c, e, o, !0)), gu(c, t, o)), v(t) && a.set(t, c), c;
}
function gu(e, t, n, r = !1) {
	let { mixins: i, extends: a } = t;
	a && gu(e, a, n, !0), i && i.forEach((t) => gu(e, t, n, !0));
	for (let i in t) if (!(r && i === "expose")) {
		let r = _u[i] || n && n[i];
		e[i] = r ? r(e[i], t[i]) : t[i];
	}
	return e;
}
var _u = {
	data: ed,
	props: rd,
	emits: rd,
	methods: nd,
	computed: nd,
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
	components: nd,
	directives: nd,
	watch: function(e, t) {
		if (!e) return t;
		if (!t) return e;
		let n = s(/* @__PURE__ */ Object.create(null), e);
		for (let r in t) n[r] = U(e[r], t[r]);
		return n;
	},
	provide: ed,
	inject: function(e, t) {
		return nd(td(e), td(t));
	}
};
function ed(e, t) {
	return t ? e ? function() {
		return s(h(e) ? e.call(this, this) : e, h(t) ? t.call(this, this) : t);
	} : t : e;
}
function td(e) {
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
function nd(e, t) {
	return e ? s(/* @__PURE__ */ Object.create(null), e, t) : t;
}
function rd(e, t) {
	return e ? d(e) && d(t) ? [.../* @__PURE__ */ new Set([...e, ...t])] : s(/* @__PURE__ */ Object.create(null), lu(e), lu(t ?? {})) : t;
}
function id() {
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
var ad = 0, od = null;
function sd(e, t, n = T) {
	let r = th(), i = re(t), a = E(t), o = cd(e, i), s = function(e) {
		return new fa(e);
	}((o, s) => {
		let c, l = T, u;
		return function(e, t) {
			return tc(e, null, { flush: "sync" });
		}(() => {
			let t = e[i];
			O(c, t) && (c = t, s());
		}), {
			get() {
				return o(), n.get ? n.get(c) : c;
			},
			set(e) {
				let o = n.set ? n.set(e) : e;
				if (!O(o, c) && !(l !== T && O(e, l))) return;
				let d = r.vnode.props, f = !!(d && (t in d || i in d || a in d) && (`onUpdate:${t}` in d || `onUpdate:${i}` in d || `onUpdate:${a}` in d));
				f || (c = e, s()), r.emit(`update:${t}`, o), O(e, l) && (O(e, o) && !O(o, u) || f && l !== T && !O(o, c)) && s(), l = e, u = o;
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
var cd = (e, t) => t === "modelValue" || t === "model-value" ? e.modelModifiers : e[`${t}Modifiers`] || e[`${re(t)}Modifiers`] || e[`${E(t)}Modifiers`];
function ld(e, t, ...n) {
	if (e.isUnmounted) return;
	let r = e.vnode.props || T, i = n, a = t.startsWith("update:"), o = a && cd(r, t.slice(7));
	o && (o.trim && (i = n.map((e) => g(e) ? e.trim() : e)), o.number && (i = i.map(se)));
	let s, c = r[s = ae(t)] || r[s = ae(re(t))];
	!c && a && (c = r[s = ae(E(t))]), c && lo(c, e, 6, i);
	let l = r[s + "Once"];
	if (l) {
		if (!e.emitted) e.emitted = {};
		else if (e.emitted[s]) return;
		e.emitted[s] = !0, lo(l, e, 6, i);
	}
}
var ud = /* @__PURE__ */ new WeakMap();
function dd(e, t, n = !1) {
	let r = n ? ud : t.emitsCache, i = r.get(e);
	if (i !== void 0) return i;
	let a = e.emits, o = {}, c = !1;
	if (!h(e)) {
		let r = (e) => {
			let n = dd(e, t, !0);
			n && (c = !0, s(o, n));
		};
		!n && t.mixins.length && t.mixins.forEach(r), e.extends && r(e.extends), e.mixins && e.mixins.forEach(r);
	}
	return !a && !c ? (v(e) && r.set(e, null), null) : (d(a) ? a.forEach((e) => o[e] = null) : s(o, a), v(e) && r.set(e, o), o);
}
function fd(e, t) {
	return !e || !a(t) ? !1 : (t = t.slice(2), t = t === "Once" ? t : t.replace(/Once$/, ""), u(e, t[0].toLowerCase() + t.slice(1)) || u(e, E(t)) || u(e, t));
}
function pd(e) {
	let { type: t, vnode: n, proxy: r, withProxy: i, propsOptions: [a], slots: s, attrs: c, emit: l, render: u, renderCache: d, props: f, data: p, setupState: m, ctx: h, inheritAttrs: g } = e, _ = us(e), v, y;
	try {
		if (n.shapeFlag & 4) {
			let e = i || r;
			v = fm(u.call(e, e, d, f, m, p, h)), y = c;
		} else {
			let e = t;
			v = fm(e.length > 1 ? e(f, {
				attrs: c,
				slots: s,
				emit: l
			}) : e(f, null)), y = t.props ? c : hd(c);
		}
	} catch (t) {
		pp.length = 0, uo(t, e, 1), v = J(K);
	}
	let b = v;
	if (y && g !== !1) {
		let e = Object.keys(y), { shapeFlag: t } = b;
		e.length && t & 7 && (a && e.some(o) && (y = gd(y, a)), b = cm(b, y, !1, !0));
	}
	return n.dirs && (b = cm(b, null, !1, !0), b.dirs = b.dirs ? b.dirs.concat(n.dirs) : n.dirs), n.transition && cc(ac(b.type) && sc(b) || b, n.transition), v = b, us(_), v;
}
function md(e, t = !0) {
	let n;
	for (let t = 0; t < e.length; t++) {
		let r = e[t];
		if (rm(r)) {
			if (r.type !== K || r.children === "v-if") {
				if (n) return;
				n = r;
			}
		} else return;
	}
	return n;
}
var hd = (e) => {
	let t;
	for (let n in e) (n === "class" || n === "style" || a(n)) && ((t ||= {})[n] = e[n]);
	return t;
}, gd = (e, t) => {
	let n = {};
	for (let r in e) o(r) && r.slice(9) in t || (n[r] = e[r]);
	return n;
};
function _d(e, t, n) {
	let r = Object.keys(t);
	if (r.length !== Object.keys(e).length) return !0;
	for (let i = 0; i < r.length; i++) {
		let a = r[i];
		if (!u(e, a) || ef(t, e, a) && !fd(n, a)) return !0;
	}
	return !1;
}
function ef(e, t, n) {
	let r = e[n], i = t[n];
	return n === "style" && v(r) && v(i) ? !et(r, i) : r !== i;
}
function tf({ vnode: e, parent: t, suspense: n }, r) {
	for (; t;) {
		let n = t.subTree;
		if (n.suspense && n.suspense.activeBranch === e && (n.suspense.vnode.el = n.el = r, e = n), n === e) (e = t.vnode).el = r, t = t.parent;
		else break;
	}
	n && n.activeBranch === e && (n.vnode.el = r);
}
var nf = {}, rf = () => Object.create(nf), af = (e) => Object.getPrototypeOf(e) === nf;
function of(e, t, n, r = !1) {
	let i = {}, a = rf();
	e.propsDefaults = /* @__PURE__ */ Object.create(null), sf(e, t, i, a);
	for (let t in e.propsOptions[0]) t in i || (i[t] = void 0);
	e.props = n ? r ? i : /* @__PURE__ */ function(e) {
		return _i(e, !1, ri, li, fi);
	}(i) : e.type.props ? i : a, e.attrs = a;
}
function sf(e, t, n, r) {
	let [i, a] = e.propsOptions, o = !1, s;
	if (t) for (let c in t) {
		if (w(c)) continue;
		let l = t[c], d;
		i && u(i, d = re(c)) ? !a || !a.includes(d) ? n[d] = l : (s ||= {})[d] = l : fd(e.emitsOptions, c) || c in r && l === r[c] || (r[c] = l, o = !0);
	}
	if (a) {
		let t = /* @__PURE__ */ z(n), r = s || T;
		for (let o = 0; o < a.length; o++) {
			let s = a[o];
			n[s] = cf(i, t, s, r[s], e, !u(r, s));
		}
	}
	return o;
}
function cf(e, t, n, r, i, a) {
	let o = e[n];
	if (o != null) {
		let e = u(o, "default");
		if (e && r === void 0) {
			let e = o.default;
			if (o.type !== Function && !o.skipFactory && h(e)) {
				let { propsDefaults: a } = i;
				if (n in a) r = a[n];
				else {
					let o = ih(i);
					r = a[n] = e.call(null, t), o();
				}
			} else r = e;
			i.ce && i.ce._setProp(n, r);
		}
		o[0] && (a && !e ? r = !1 : o[1] && (r === "" || r === E(n)) && (r = !0));
	}
	return r;
}
var lf = /* @__PURE__ */ new WeakMap();
function uf(e, t, n = !1) {
	let r = n ? lf : t.propsCache, i = r.get(e);
	if (i) return i;
	let a = e.props, o = {}, c = [], l = !1;
	if (!h(e)) {
		let r = (e) => {
			l = !0;
			let [n, r] = uf(e, t, !0);
			s(o, n), r && c.push(...r);
		};
		!n && t.mixins.length && t.mixins.forEach(r), e.extends && r(e.extends), e.mixins && e.mixins.forEach(r);
	}
	if (!a && !l) return v(e) && r.set(e, ce), ce;
	if (d(a)) for (let e = 0; e < a.length; e++) {
		let t = re(a[e]);
		df(t) && (o[t] = T);
	}
	else if (a) for (let e in a) {
		let t = re(e);
		if (df(t)) {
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
function df(e) {
	return e[0] !== "$" && !w(e);
}
var ff = (e) => e === "_" || e === "_ctx" || e === "$stable", pf = (e) => d(e) ? e.map(fm) : [fm(e)], mf = (e, t, n) => {
	if (t._n) return t;
	let r = ds((...e) => pf(t(...e)), n);
	return r._c = !1, r;
}, hf = (e, t, n) => {
	let r = e._ctx;
	for (let n in e) {
		if (ff(n)) continue;
		let i = e[n];
		if (h(i)) t[n] = mf(n, i, r);
		else if (i != null) {
			let e = pf(i);
			t[n] = () => e;
		}
	}
}, gf = (e, t) => {
	let n = pf(t);
	e.slots.default = () => n;
}, _f = (e, t, n) => {
	for (let r in t) (n || !ff(r)) && (e[r] = t[r]);
}, ep = (e, t, n) => {
	let r = e.slots = rf();
	if (e.vnode.shapeFlag & 32) {
		let e = t._;
		e ? (_f(r, t, n), n && k(r, "_", e, !0)) : hf(t, r);
	} else t && gf(e, t);
}, tp = (e, t, n) => {
	let { vnode: r, slots: i } = e, a = !0, o = T;
	if (r.shapeFlag & 32) {
		let e = t._;
		e ? n && e === 1 ? a = !1 : _f(i, t, n) : (a = !t.$stable, hf(t, i)), o = t;
	} else t && (gf(e, t), o = { default: 1 });
	if (a) for (let e in i) !ff(e) && o[e] == null && delete i[e];
}, W = function(e, t) {
	t && t.pendingBranch ? d(e) ? t.effects.push(...e) : t.effects.push(e) : function(e) {
		if (!d(e)) ho && e.id === -1 ? ho.splice(go + 1, 0, e) : e.flags & 1 || (mo.push(e), e.flags |= 1);
		else for (let t = 0; t < e.length; t++) mo.push(e[t]);
		rs();
	}(e);
};
function np(e) {
	return function(e, t) {
		let n = ue();
		n.__VUE__ = !0;
		let { insert: r, remove: i, patchProp: a, createElement: o, createText: c, createComment: l, setText: d, setElementText: f, parentNode: p, nextSibling: m, setScopeId: g = N, insertStaticContent: _ } = e, y = (e, t, n, r = null, i = null, a = null, o = void 0, s = null, c = !!t.dynamicChildren) => {
			if (e === t) return;
			e && !im(e, t) && (r = nt(e), P(e, i, a, !0), e = null), t.patchFlag === -2 && (c = !1, t.dynamicChildren = null), t.dynamicChildren && e && e.dynamicChildren && e.dynamicChildren.hasOnce && (t.dynamicChildren === ce && (t.dynamicChildren = []), t.dynamicChildren.hasOnce = !0);
			let { type: l, ref: u, shapeFlag: d } = t;
			switch (l) {
				case dp:
					b(e, t, n, r);
					break;
				case K:
					x(e, t, n, r);
					break;
				case fp:
					e ?? S(t, n, r, o);
					break;
				case G:
					se(e, t, n, r, i, a, o, s, c);
					break;
				default: d & 1 ? te(e, t, n, r, i, a, o, s, c) : d & 6 ? le(e, t, n, r, i, a, o, s, c) : (d & 64 || d & 128) && l.process(e, t, n, r, i, a, o, s, c, it);
			}
			u != null && i ? mc(u, e && e.ref, a, t || e, !t) : u == null && e && e.ref != null && mc(e.ref, null, a, e, !0);
		}, b = (e, t, n, i) => {
			if (e == null) r(t.el = c(t.children), n, i);
			else {
				let n = t.el = e.el;
				t.children !== e.children && d(n, t.children);
			}
		}, x = (e, t, n, i) => {
			e == null ? r(t.el = l(t.children || ""), n, i) : t.el = e.el;
		}, S = (e, t, n, r) => {
			[e.el, e.anchor] = _(e.children, t, n, r, e.el, e.anchor);
		}, ee = ({ el: e, anchor: t }, n, i) => {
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
					n && n._beginPatch(), ae(e, t, i, a, o, s, c);
				} finally {
					n && n._endPatch();
				}
			}
		}, ne = (e, t, n, i, s, c, l, u) => {
			let d, p, { props: m, shapeFlag: h, transition: g, dirs: _ } = e;
			if (d = e.el = o(e.type, c, m && m.is, m), h & 8 ? f(d, e.children) : h & 16 && D(e.children, d, null, i, s, rp(e, c), l, u), _ && ps(e, null, i, "created"), ie(d, e, e.scopeId, l, i), m) {
				for (let e in m) e !== "value" && !w(e) && a(d, e, null, m[e], c, i);
				"value" in m && a(d, "value", null, m.value, c), (p = m.onVnodeBeforeMount) && gm(p, i, e);
			}
			_ && ps(e, null, i, "beforeMount");
			let v = function(e, t) {
				return (!e || e && !e.pendingBranch) && t && !t.persisted;
			}(s, g);
			v ? g.beforeEnter(d) : g && !g.persisted && (d[up] = !0), r(d, t, n), ((p = m && m.onVnodeMounted) || v || _) && W(() => {
				p && gm(p, i, e), v && g.enter(d), _ && ps(e, null, i, "mounted");
			}, s);
		}, ie = (e, t, n, r, i) => {
			if (n && g(e, n), r) for (let t = 0; t < r.length; t++) g(e, r[t]);
			if (i) {
				let n = i.subTree;
				if (t === n || lp(n.type) && (n.ssContent === t || n.ssFallback === t)) {
					let t = i.vnode;
					ie(e, t, t.scopeId, t.slotScopeIds, i.parent);
				}
			}
		}, D = (e, t, n, r, i, a, o, s, c = 0) => {
			for (let l = c; l < e.length; l++) {
				let c = e[l] = s ? pm(e[l]) : fm(e[l]);
				y(null, c, t, n, r, i, a, o, s);
			}
		}, ae = (e, t, n, r, i, o, s) => {
			let c = t.el = e.el, { patchFlag: l, dynamicChildren: u, dirs: d } = t;
			l |= e.patchFlag & 16;
			let p = e.props || T, m = t.props || T, h;
			if (n && ip(n, !1), (h = m.onVnodeBeforeUpdate) && gm(h, n, t, e), d && ps(t, e, n, "beforeUpdate"), n && ip(n, !0), u && (!e.dynamicChildren || e.dynamicChildren.length !== u.length) && (l = 0, s = !1, u = null), (p.innerHTML && m.innerHTML == null || p.textContent && m.textContent == null) && f(c, ""), u ? O(e.dynamicChildren, u, c, n, r, rp(t, i), o) : s || M(e, t, c, null, n, r, rp(t, i), o, !1), l > 0) {
				if (l & 16) k(c, p, m, n, i);
				else if (l & 2 && p.class !== m.class && a(c, "class", null, m.class, i), l & 4 && a(c, "style", p.style, m.style, i), l & 8) {
					let e = t.dynamicProps;
					for (let t = 0; t < e.length; t++) {
						let r = e[t], o = p[r], s = m[r];
						(s !== o || r === "value") && a(c, r, o, s, i, n);
					}
				}
				l & 1 && e.children !== t.children && f(c, t.children);
			} else !s && u == null && k(c, p, m, n, i);
			((h = m.onVnodeUpdated) || d) && W(() => {
				h && gm(h, n, t, e), d && ps(t, e, n, "updated");
			}, r);
		}, O = (e, t, n, r, i, a, o) => {
			for (let s = 0; s < t.length; s++) {
				let c = e[s], l = t[s], u = c.el || cp(c), d = u && (c.type === G || !im(c, l) || c.shapeFlag & 198) ? p(u) : n;
				y(c, l, d, null, r, i, a, o, !0);
			}
		}, k = (e, t, n, r, i) => {
			if (t !== n) {
				if (t !== T) for (let o in t) !w(o) && !(o in n) && a(e, o, t[o], null, i, r);
				for (let o in n) {
					if (w(o)) continue;
					let s = n[o], c = t[o];
					s !== c && o !== "value" && a(e, o, c, s, i, r);
				}
				"value" in n && a(e, "value", t.value, n.value, i);
			}
		}, se = (e, t, n, i, a, o, s, l, u) => {
			let d = t.el = e ? e.el : c(""), f = t.anchor = e ? e.anchor : c(""), { patchFlag: p, dynamicChildren: m, slotScopeIds: h } = t;
			h && (l = l ? l.concat(h) : h), e == null ? (r(d, n, i), r(f, n, i), D(t.children || [], n, f, a, o, s, l, u)) : p > 0 && p & 64 && m && e.dynamicChildren && e.dynamicChildren.length === m.length ? (O(e.dynamicChildren, m, n, a, o, s, l), (t.key != null || a && t === a.subTree) && ap(e, t, !0)) : M(e, t, n, f, a, o, s, l, u);
		}, le = (e, t, n, r, i, a, o, s, c) => {
			t.slotScopeIds = s, e == null ? t.shapeFlag & 512 ? i.ctx.activate(t, n, r, o, c) : A(t, n, r, i, a, o, c) : j(e, t, c);
		}, A = (e, t, n, r, i, a, o) => {
			let s = e.component = function(e, t, n) {
				let r = e.type, i = (t ? t.appContext : e.appContext) || _m, a = {
					uid: eh++,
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
					propsOptions: uf(r, i),
					emitsOptions: dd(r, i),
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
				return a.ctx = { _: a }, a.root = t ? t.root : a, a.emit = ld.bind(null, a), e.ce && e.ce(a), a;
			}(e, r, i);
			if (nl(e) && (s.ctx.renderer = it), ch(s, !1, o), s.asyncDep) {
				if (i && i.registerDep(s, de, o, a), !e.el) {
					let r = s.subTree = J(K);
					x(null, r, t, n), e.placeholder = r.el;
				}
			} else de(s, e, t, n, i, a, o);
		}, j = (e, t, n) => {
			let r = t.component = e.component;
			if (function(e, t, n) {
				let { props: r, children: i, component: a } = e, { props: o, children: s, patchFlag: c } = t, l = a.emitsOptions;
				if (t.dirs || t.transition) return !0;
				if (n && c >= 0) {
					if (c & 1024) return !0;
					if (c & 16) return r ? _d(r, o, l) : !!o;
					if (c & 8) {
						let e = t.dynamicProps;
						for (let t = 0; t < e.length; t++) {
							let n = e[t];
							if (ef(o, r, n) && !fd(l, n)) return !0;
						}
					}
				} else return (i || s) && (!s || !s.$stable) ? !0 : r === o ? !1 : r ? !o || _d(r, o, l) : !!o;
				return !1;
			}(e, t, n)) {
				if (r.asyncDep && !r.asyncResolved) {
					t.el = e.el, t.placeholder = e.placeholder, fe(r, t, n);
					return;
				}
				r.next = t, r.update();
			} else t.el = e.el, t.placeholder = e.placeholder, r.vnode = t;
		}, de = (e, t, n, r, i, a, o) => {
			let s = () => {
				if (e.isMounted) {
					let { next: t, bu: n, u: r, parent: s, vnode: c } = e;
					{
						let n = op(e);
						if (n) {
							t && (t.el = c.el, fe(e, t, o)), n.asyncDep.then(() => {
								let t = () => {
									e.job.flags & 8 || (i && i.pendingBranch ? W(t, i) : l());
								};
								t.flags = 48, W(t, i);
							});
							return;
						}
					}
					let u = t, d;
					ip(e, !1), t ? (t.el = c.el, fe(e, t, o)) : t = c, n && oe(n), (d = t.props && t.props.onVnodeBeforeUpdate) && gm(d, s, t, c), ip(e, !0);
					let f = pd(e), m = e.subTree;
					e.subTree = f, y(m, f, p(m.el || cp(m)), nt(m), e, i, a), t.el = f.el, u === null && tf(e, f.el), r && W(r, i), (d = t.props && t.props.onVnodeUpdated) && W(() => gm(d, s, t, c), i);
				} else {
					let o, { el: s, props: c } = t, { bm: l, m: u, parent: d, root: f, type: p } = e, m = _c(t);
					if (ip(e, !1), l && oe(l), !m && (o = c && c.onVnodeBeforeMount) && gm(o, d, t), ip(e, !0), s && ot) {
						let t = () => {
							e.subTree = pd(e), ot(s, e.subTree, e, i, null);
						};
						m && p.__asyncHydrate ? p.__asyncHydrate(s, e, t) : t();
					} else {
						f.ce && f.ce._hasShadowRoot() && f.ce._injectChildStyle(p, e.parent ? e.parent.type : void 0);
						let o = e.subTree = pd(e);
						y(null, o, n, r, e, i, a), t.el = o.el;
					}
					if (u && W(u, i), !m && (o = c && c.onVnodeMounted)) {
						let e = t;
						W(() => gm(o, d, e), i);
					}
					(t.shapeFlag & 256 || d && _c(d.vnode) && d.vnode.shapeFlag & 256) && e.a && W(e.a, i), e.isMounted = !0, t = n = r = null;
				}
			};
			e.scope.on();
			let c = e.effect = new ut(s);
			e.scope.off();
			let l = e.update = c.run.bind(c), u = e.job = c.runIfDirty.bind(c);
			u.i = e, u.id = e.uid, c.scheduler = () => ns(u), ip(e, !0), l();
		}, fe = (e, t, n) => {
			t.component = e;
			let r = e.vnode.props;
			e.vnode = t, e.next = null, function(e, t, n, r) {
				let { props: i, attrs: a, vnode: { patchFlag: o } } = e, s = /* @__PURE__ */ z(i), [c] = e.propsOptions, l = !1;
				if ((r || o > 0) && !(o & 16)) {
					if (o & 8) {
						let n = e.vnode.dynamicProps;
						for (let r = 0; r < n.length; r++) {
							let o = n[r];
							if (fd(e.emitsOptions, o)) continue;
							let d = t[o];
							if (c) {
								if (u(a, o)) d !== a[o] && (a[o] = d, l = !0);
								else {
									let t = re(o);
									i[t] = cf(c, s, t, d, e, !1);
								}
							} else d !== a[o] && (a[o] = d, l = !0);
						}
					}
				} else {
					sf(e, t, i, a) && (l = !0);
					let r;
					for (let a in s) t && (u(t, a) || (r = E(a)) !== a && u(t, r)) || (c ? n && (n[a] !== void 0 || n[r] !== void 0) && (i[a] = cf(c, s, a, void 0, e, !0)) : delete i[a]);
					if (a !== s) for (let e in a) t && u(t, e) || (delete a[e], l = !0);
				}
				l && tr(e.attrs, "set", "");
			}(e, t.props, r, n), tp(e, t.children, n), cn(), is(e), ln();
		}, M = (e, t, n, r, i, a, o, s, c = !1) => {
			let l = e && e.children, u = e ? e.shapeFlag : 0, d = t.children, { patchFlag: p, shapeFlag: m } = t;
			if (p > 0) {
				if (p & 128) {
					me(l, d, n, r, i, a, o, s, c);
					return;
				}
				if (p & 256) {
					pe(l, d, n, r, i, a, o, s, c);
					return;
				}
			}
			m & 8 ? (u & 16 && tt(l, i, a), d !== l && f(n, d)) : u & 16 ? m & 16 ? me(l, d, n, r, i, a, o, s, c) : tt(l, i, a, !0) : (u & 8 && f(n, ""), m & 16 && D(d, n, r, i, a, o, s, c));
		}, pe = (e, t, n, r, i, a, o, s, c) => {
			e ||= ce, t ||= ce;
			let l = e.length, u = t.length, d = Math.min(l, u), f = 0;
			for (; f < d; f++) {
				let r = t[f] = c ? pm(t[f]) : fm(t[f]);
				y(e[f], r, n, null, i, a, o, s, c);
			}
			l > u ? tt(e, i, a, !0, !1, d) : D(t, n, r, i, a, o, s, c, d);
		}, me = (e, t, n, r, i, a, o, s, c) => {
			let l = 0, u = t.length, d = e.length - 1, f = u - 1;
			for (; l <= d && l <= f;) {
				let r = e[l], u = t[l] = c ? pm(t[l]) : fm(t[l]);
				if (im(r, u)) y(r, u, n, null, i, a, o, s, c);
				else break;
				l++;
			}
			for (; l <= d && l <= f;) {
				let r = e[d], l = t[f] = c ? pm(t[f]) : fm(t[f]);
				if (im(r, l)) y(r, l, n, null, i, a, o, s, c);
				else break;
				d--, f--;
			}
			if (l > d) {
				if (l <= f) {
					let e = f + 1, d = e < u ? t[e].el : r;
					for (; l <= f;) y(null, t[l] = c ? pm(t[l]) : fm(t[l]), n, d, i, a, o, s, c), l++;
				}
			} else if (l > f) for (; l <= d;) P(e[l], i, a, !0), l++;
			else {
				let p = l, m = l, h = /* @__PURE__ */ new Map();
				for (l = m; l <= f; l++) {
					let e = t[l] = c ? pm(t[l]) : fm(t[l]);
					e.key != null && h.set(e.key, l);
				}
				let g, _ = 0, v = f - m + 1, b = !1, x = 0, S = Array(v);
				for (l = 0; l < v; l++) S[l] = 0;
				for (l = p; l <= d; l++) {
					let r = e[l], u;
					if (_ >= v) P(r, i, a, !0);
					else {
						if (r.key != null) u = h.get(r.key);
						else for (g = m; g <= f; g++) if (S[g - m] === 0 && im(r, t[g])) {
							u = g;
							break;
						}
						u === void 0 ? P(r, i, a, !0) : (S[u - m] = l + 1, u >= x ? x = u : b = !0, y(r, t[u], n, null, i, a, o, s, c), _++);
					}
				}
				let ee = b ? function(e) {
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
				}(S) : ce;
				for (g = ee.length - 1, l = v - 1; l >= 0; l--) {
					let e = m + l, d = t[e], f = t[e + 1], p = e + 1 < u ? f.el || cp(f) : r;
					S[l] === 0 ? y(null, d, n, p, i, a, o, s, c) : b && (g < 0 || l !== ee[g] ? he(d, n, p, 2) : g--);
				}
			}
		}, he = (e, t, n, a, o = null) => {
			let { el: s, type: c, transition: l, children: u, shapeFlag: d } = e;
			if (d & 6) he(e.component.subTree, t, n, a);
			else if (d & 128) e.suspense.move(t, n, a);
			else if (d & 64) c.move(e, t, n, it);
			else if (c === G) {
				r(s, t, n);
				for (let e = 0; e < u.length; e++) he(u[e], t, n, a);
				r(e.anchor, t, n);
			} else if (c === fp) ee(e, t, n);
			else if (a !== 2 && d & 1 && l) {
				if (a === 0) l.persisted && !s[oc] ? r(s, t, n) : (l.beforeEnter(s), r(s, t, n), W(() => l.enter(s), o));
				else {
					let { leave: a, delayLeave: o, afterLeave: c } = l, u = () => {
						e.ctx.isUnmounted ? i(s) : r(s, t, n);
					}, d = () => {
						let e = s._isLeaving || !!s[oc];
						s._isLeaving && s[oc](!0), l.persisted && !e ? u() : a(s, () => {
							u(), c && c();
						});
					};
					o ? o(s, u, d) : d();
				}
			} else r(s, t, n);
		}, P = (e, t, n, r = !1, i = !1) => {
			let { type: a, props: o, ref: s, children: c, dynamicChildren: l, shapeFlag: u, patchFlag: d, dirs: f, cacheIndex: p, memo: m } = e;
			if ((d === -2 || l && l.hasOnce) && (i = !1), s != null && (cn(), mc(s, null, n, e, !0), ln()), p == null || e.ctx && e.ctx !== t || (t.renderCache[p] = void 0), u & 256 && t.ctx.deactivate(e)) return;
			let h = u & 1 && f, g = !_c(e), _;
			if (g && (_ = o && o.onVnodeBeforeUnmount) && gm(_, t, e), u & 6) et(e.component, n, r);
			else {
				if (u & 128) {
					e.suspense.unmount(n, r);
					return;
				}
				h && ps(e, null, t, "beforeUnmount"), u & 64 ? e.type.remove(e, t, n, it, r) : l && !l.hasOnce && (a !== G || d > 0 && d & 64) ? tt(l, t, n, !1, !0) : (a === G && d & 384 || !i && u & 16) && tt(c, t, n), r && ge(e);
			}
			let v = m != null && p == null;
			(g && (_ = o && o.onVnodeUnmounted) || h || v) && W(() => {
				_ && gm(_, t, e), h && ps(e, null, t, "unmounted"), v && (e.el = null);
			}, n);
		}, ge = (e) => {
			let { type: t, el: n, anchor: r, transition: a } = e, o = t === G;
			if (o && !a) {
				_e(n, r);
				return;
			}
			if (t === fp) {
				C(e), a && !a.persisted && a.afterLeave && a.afterLeave();
				return;
			}
			let s = o ? lc(e) : e, c = () => {
				o ? p(n) && _e(n, r) : i(n), a && !a.persisted && a.afterLeave && a.afterLeave();
			};
			if (s && s.shapeFlag & 1 && a && !a.persisted) {
				let { leave: e, delayLeave: t } = a, n = s.el, r = () => e(n, c);
				t ? t(n, c, r) : r();
			} else c();
		}, _e = (e, t) => {
			let n;
			for (; e !== t;) n = m(e), i(e), e = n;
			i(t);
		}, et = (e, t, n) => {
			let { bum: r, scope: i, job: a, subTree: o, um: s, m: c, a: l } = e;
			sp(c), sp(l), r && oe(r), i.stop(), a ? (a.flags |= 8, P(o, e, t, n)) : o && (o.transition = e.vnode.transition, P(o, e, t, n)), s && W(s, t);
			let u = () => {
				e.isUnmounted = !0;
			};
			u.flags = 16, W(u, t);
		}, tt = (e, t, n, r = !1, i = !1, a = 0) => {
			for (let o = a; o < e.length; o++) P(e[o], t, n, r, i);
		}, nt = (e) => {
			if (e.shapeFlag & 6) return nt(e.component.subTree);
			if (e.shapeFlag & 128) return e.suspense.next();
			let t = m(e.anchor || e.el), n = t && t[ic];
			return n ? m(n) : t;
		}, rt = (e, t, n) => {
			(function(e, t) {
				if (os) {
					e();
					return;
				}
				let n = t === void 0 ? void 0 : new Set(mo);
				e(), os = !0;
				try {
					is(void 0, t), as(void 0, n, t);
				} finally {
					os = !1;
				}
			})(() => {
				e == null ? t._vnode && P(t._vnode, null, null, !0) : y(t._vnode || null, e, t, null, null, null, n), t._vnode = e;
			}, e && t._vnode ? void 0 : e && e.component ? e.component.uid : eh);
		}, it = {
			p: y,
			um: P,
			m: he,
			r: ge,
			mt: A,
			mc: D,
			pc: M,
			pbc: O,
			n: nt,
			o: e
		}, at, ot;
		return {
			render: rt,
			hydrate: at,
			createApp: function(e, t) {
				return function(t, n = null) {
					h(t) || (t = s({}, t)), n != null && !v(n) && (n = null);
					let r = id(), i = /* @__PURE__ */ new WeakSet(), a = [], o = !1, c = r.app = {
						_uid: ad++,
						_component: t,
						_props: n,
						_container: null,
						_context: r,
						_instance: null,
						version: gh,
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
								return a.appContext = r, s === !0 ? s = "svg" : s === !1 && (s = void 0), e(a, i, s), o = !0, c._container = i, i.__vue_app__ = c, ph(a.component);
							}
						},
						onUnmount(e) {
							a.push(e);
						},
						unmount() {
							o && (lo(a, c._instance, 16), e(null, c._container), delete c._container.__vue_app__);
						},
						provide(e, t) {
							return r.provides[e] = t, c;
						},
						runWithContext(e) {
							let t = od;
							od = c;
							try {
								return e();
							} finally {
								od = t;
							}
						}
					};
					return c;
				};
			}(rt, at)
		};
	}(e);
}
function rp({ type: e, props: t }, n) {
	return n === "svg" && e === "foreignObject" || n === "mathml" && e === "annotation-xml" && t && t.encoding && t.encoding.includes("html") ? void 0 : n;
}
function ip({ effect: e, job: t }, n) {
	n ? (e.flags |= 32, t.flags |= 4) : (e.flags &= -33, t.flags &= -5);
}
function ap(e, t, n = !1) {
	let r = e.children, i = t.children;
	if (d(r) && d(i)) for (let e = 0; e < r.length; e++) {
		let t = r[e], a = i[e];
		a.shapeFlag & 1 && !a.dynamicChildren && ((a.patchFlag <= 0 || a.patchFlag === 32) && (a = i[e] = pm(i[e]), a.el = t.el), !n && a.patchFlag !== -2 && ap(t, a)), a.type === dp && (a.patchFlag === -1 && (a = i[e] = pm(a)), a.el = t.el), a.type === K && !a.el && (a.el = t.el);
	}
}
function op(e) {
	let t = e.subTree.component;
	if (t) return t.asyncDep && !t.asyncResolved ? t : op(t);
}
function sp(e) {
	if (e) for (let t = 0; t < e.length; t++) e[t].flags |= 8;
}
function cp(e) {
	if (e.placeholder) return e.placeholder;
	let t = e.component;
	if (t) return cp(t.subTree);
	let n = e.suspense;
	return n && n.activeBranch ? cp(n.activeBranch) : null;
}
var lp = (e) => e.__isSuspense, up = /* @__PURE__ */ Symbol("_deferredEnter"), G = /* @__PURE__ */ Symbol.for("v-fgt"), dp = /* @__PURE__ */ Symbol.for("v-txt"), K = /* @__PURE__ */ Symbol.for("v-cmt"), fp = /* @__PURE__ */ Symbol.for("v-stc"), pp = [], q = null;
function mp(e = !1) {
	pp.push(q = e ? null : []);
}
function hp() {
	pp.pop(), q = pp[pp.length - 1] || null;
}
var gp = 1;
function _p(e, t = !1) {
	gp += e, e < 0 && q && t && (q.hasOnce = !0);
}
function em(e) {
	return e.dynamicChildren = gp > 0 ? q || ce : null, hp(), gp > 0 && q && q.push(e), e;
}
function tm(e, t, n, r, i, a) {
	return em(sm(e, t, n, r, i, a, !0));
}
function nm(e, t, n, r, i) {
	return em(J(e, t, n, r, i, !0));
}
function rm(e) {
	return e ? e.__v_isVNode === !0 : !1;
}
function im(e, t) {
	return e.type === t.type && e.key === t.key;
}
var am = ({ key: e }) => e ?? null, om = ({ ref: e, ref_key: t, ref_for: n }) => (typeof e == "number" && (e = "" + e), e == null ? null : g(e) || /* @__PURE__ */ B(e) || h(e) ? {
	i: H,
	r: e,
	k: t,
	f: !!n
} : e);
function sm(e, t = null, n = null, r = 0, i = null, a = e === G ? 0 : 1, o = !1, s = !1) {
	let c = {
		__v_isVNode: !0,
		__v_skip: !0,
		type: e,
		props: t,
		key: t && am(t),
		ref: t && om(t),
		scopeId: ls,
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
	return s ? (mm(c, n), a & 128 && e.normalize(c)) : n && (c.shapeFlag |= g(n) ? 8 : 16), gp > 0 && !o && q && (c.patchFlag > 0 || a & 6) && c.patchFlag !== 32 && q.push(c), c;
}
var J = function(e, t = null, n = null, r = 0, i = null, a = !1) {
	var o;
	if (e && e !== tu || (e = K), rm(e)) {
		let r = cm(e, t, !0);
		return n && mm(r, n), gp > 0 && !a && q && (r.shapeFlag & 6 ? q[q.indexOf(e)] = r : q.push(r)), r.patchFlag = -2, r;
	}
	if (o = e, h(o) && "__vccOpts" in o && (e = e.__vccOpts), t) {
		t = function(e) {
			return e ? /* @__PURE__ */ na(e) ? s({}, e) : af(e) ? s({}, e[dh] || e) : e : null;
		}(t);
		let { class: e, style: n } = t;
		e && !g(e) && (t.class = pe(e)), v(n) && (/* @__PURE__ */ na(n) && !d(n) && (n = s({}, n)), t.style = A(n));
	}
	let c = g(e) ? 1 : lp(e) ? 128 : ac(e) ? 64 : v(e) ? 4 : h(e) ? 2 : 0;
	return sm(e, t, n, r, i, c, a, !0);
};
function cm(e, t, n = !1, r = !1) {
	let { props: i, ref: a, patchFlag: o, children: s, transition: c } = e, l = t ? hm(i || {}, t) : i, u = {
		__v_isVNode: !0,
		__v_skip: !0,
		type: e.type,
		props: l,
		key: l && am(l),
		ref: t && t.ref ? n && a ? d(a) ? a.concat(om(t)) : [a, om(t)] : om(t) : a,
		scopeId: e.scopeId,
		slotScopeIds: e.slotScopeIds,
		children: s,
		target: e.target,
		targetStart: e.targetStart,
		targetAnchor: e.targetAnchor,
		staticCount: e.staticCount,
		shapeFlag: e.shapeFlag,
		patchFlag: t && e.type !== G ? o === -1 ? 16 : o | 16 : o,
		dynamicProps: e.dynamicProps,
		dynamicChildren: e.dynamicChildren,
		appContext: e.appContext,
		dirs: e.dirs,
		transition: c,
		component: e.component,
		suspense: e.suspense,
		ssContent: e.ssContent && cm(e.ssContent),
		ssFallback: e.ssFallback && cm(e.ssFallback),
		placeholder: e.placeholder,
		el: e.el,
		anchor: e.anchor,
		ctx: e.ctx,
		ce: e.ce,
		cacheIndex: e.cacheIndex
	};
	return c && r && cc(u, c.clone(u)), u;
}
function lm(e = " ", t = 0) {
	return J(dp, null, e, t);
}
function um(e, t) {
	let n = J(fp, null, e);
	return n.staticCount = t, n;
}
function dm(e = "", t = !1) {
	return t ? (mp(), nm(K, null, e)) : J(K, null, e);
}
function fm(e) {
	return e == null || typeof e == "boolean" ? J(K) : d(e) ? J(G, null, e.slice()) : rm(e) ? pm(e) : J(dp, null, String(e));
}
function pm(e) {
	return e.el === null && e.patchFlag !== -1 || e.memo ? e : cm(e);
}
function mm(e, t) {
	let n = 0, { shapeFlag: r } = e;
	if (t == null) t = null;
	else if (d(t)) n = 16;
	else if (typeof t == "object") {
		if (r & 65) {
			let n = t.default;
			n && (n._c && (n._d = !1), mm(e, n()), n._c && (n._d = !0));
			return;
		}
		{
			n = 32;
			let r = t._;
			!r && !af(t) ? t._ctx = H : r === 3 && H && (H.slots._ === 1 ? t._ = 1 : (t._ = 2, e.patchFlag |= 1024));
		}
	} else if (h(t)) {
		if (r & 65) {
			mm(e, { default: t });
			return;
		}
		t = {
			default: t,
			_ctx: H
		}, n = 32;
	} else t = String(t), r & 64 ? (n = 16, t = [lm(t)]) : n = 8;
	e.children = t, e.shapeFlag |= n;
}
function hm(...e) {
	let t = {};
	for (let n = 0; n < e.length; n++) {
		let r = e[n];
		for (let e in r) if (e === "class") t.class !== r.class && (t.class = pe([t.class, r.class]));
		else if (e === "style") t.style = A([t.style, r.style]);
		else if (a(e)) {
			let n = t[e], i = r[e];
			i && n !== i && !(d(n) && n.includes(i)) ? t[e] = n ? [].concat(n, i) : i : i == null && n == null && !o(e) && (t[e] = i);
		} else e !== "" && (t[e] = r[e]);
	}
	return t;
}
function gm(e, t, n, r = null) {
	lo(e, t, 7, [n, r]);
}
var _m = /* @__PURE__ */ id(), eh = 0, Y = null, th = () => Y || H, nh, rh;
{
	let e = ue(), t = (t, n) => {
		let r;
		return (r = e[t]) || (r = e[t] = []), r.push(n), (e) => {
			r.length > 1 ? r.forEach((t) => t(e)) : r[0](e);
		};
	};
	nh = t("__VUE_INSTANCE_SETTERS__", (e) => Y = e), rh = t("__VUE_SSR_SETTERS__", (e) => sh = e);
}
var ih = (e) => {
	let t = Y;
	return nh(e), e.scope.on(), () => {
		e.scope.off(), nh(t);
	};
}, ah = () => {
	Y && Y.scope.off(), nh(null);
};
function oh(e) {
	return e.vnode.shapeFlag & 4;
}
var sh = !1;
function ch(e, t = !1, n = !1) {
	t && rh(t);
	let { props: r, children: i } = e.vnode, a = oh(e);
	of(e, r, a, t), ep(e, i, n || t);
	let o = a ? function(e, t) {
		let n = e.type;
		e.accessCache = /* @__PURE__ */ Object.create(null), e.proxy = new Proxy(e.ctx, cu);
		let { setup: r } = n;
		if (r) {
			cn();
			let n = e.setupContext = r.length > 1 ? function(e) {
				return {
					attrs: new Proxy(e.attrs, fh),
					slots: e.slots,
					emit: e.emit,
					expose: (t) => {
						e.exposed = t || {};
					}
				};
			}(e) : null, i = ih(e), a = co(r, e, 0, [e.props, n]), o = y(a);
			if (ln(), i(), (o || e.sp) && !_c(e) && dc(e), o) {
				if (a.then(ah, ah), t) return a.then((n) => {
					rh(!0);
					try {
						lh(e, n, t);
					} finally {
						rh(!1);
					}
				}).catch((t) => {
					uo(t, e, 0, void 0, !0), e.ssrRender = (e, t) => t("<!---->");
				});
				e.asyncDep = a;
			} else lh(e, a, t);
		} else uh(e, t);
	}(e, t) : void 0;
	return t && rh(!1), o;
}
function lh(e, t, n) {
	h(t) ? e.type.__ssrInlineRender ? e.ssrRender = t : e.render = t : v(t) && (e.setupState = da(t)), uh(e, n);
}
function uh(e, t, n) {
	let r = e.type;
	e.render ||= r.render || N;
	{
		let t = ih(e);
		cn();
		try {
			du(e);
		} finally {
			ln(), t();
		}
	}
}
var dh = /* @__PURE__ */ Symbol(), fh = { get(e, t) {
	return L(e, "get", ""), t === dh ? e : e[t];
} };
function ph(e) {
	var t;
	return e.exposed ? e.exposeProxy ||= new Proxy(da((t = e.exposed, !u(t, "__v_skip") && Object.isExtensible(t) && k(t, "__v_skip", !0), t)), {
		get(t, n) {
			if (n in t) return t[n];
			if (n in ou) return ou[n](e);
		},
		has(e, t) {
			return t in e || t in ou;
		}
	}) : e.proxy;
}
var mh = (e, t) => /* @__PURE__ */ to(e, t, sh);
function hh(e, t, n) {
	try {
		_p(-1);
		let r = arguments.length;
		return r === 2 ? v(t) && !d(t) ? rm(t) ? J(e, null, [t]) : J(e, t) : J(e, null, t) : (r > 3 ? n = Array.prototype.slice.call(arguments, 2) : r === 3 && rm(n) && (n = [n]), J(e, t, n));
	} finally {
		_p(1);
	}
}
var gh = "3.5.46";
// node_modules/clsx/dist/clsx.mjs
function _h(e) {
	var t, n, r = "";
	if (typeof e == "string" || typeof e == "number") r += e;
	else if (typeof e == "object") {
		if (Array.isArray(e)) {
			var i = e.length;
			for (t = 0; t < i; t++) e[t] && (n = _h(e[t])) && (r && (r += " "), r += n);
		} else for (n in e) e[n] && (r && (r += " "), r += n);
	}
	return r;
}
function eg() {
	for (var e, t, n = 0, r = "", i = arguments.length; n < i; n++) (e = arguments[n]) && (t = _h(e)) && (r && (r += " "), r += t);
	return r;
}
// node_modules/class-variance-authority/dist/index.mjs
var tg = (e) => typeof e == "boolean" ? `${e}` : e === 0 ? "0" : e, ng = eg, rg = (e, t) => (n) => {
	if (t?.variants == null) return ng(e, n?.class, n?.className);
	let { variants: r, defaultVariants: i } = t, a = Object.keys(r).map((e) => {
		let t = n?.[e], a = i?.[e];
		if (t === null) return null;
		let o = tg(t) || tg(a);
		return r[e][o];
	}), o = n && Object.entries(n).reduce((e, t) => {
		let [n, r] = t;
		return r === void 0 || (e[n] = r), e;
	}, {});
	return ng(e, a, t?.compoundVariants?.reduce((e, t) => {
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
ig = rg("inline-flex items-center justify-center rounded-md text-base font-medium ring-offset-background transition-colors focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 cursor-pointer select-none", {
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
ag = (e, t) => {
	let n = Array(e.length + t.length);
	for (let t = 0; t < e.length; t++) n[t] = e[t];
	for (let r = 0; r < t.length; r++) n[e.length + r] = t[r];
	return n;
}, og = (e = /* @__PURE__ */ new Map(), t = null, n) => ({
	nextPart: e,
	validators: t,
	classGroupId: n
}), sg = "-", cg = [], lg = "arbitrary..", ug = (e) => {
	let t = pg(e), { conflictingClassGroups: n, conflictingClassGroupModifiers: r } = e;
	return {
		getClassGroupId: (e) => {
			if (e.startsWith("[") && e.endsWith("]")) return fg(e);
			let n = e.split(sg);
			return dg(n, +(n[0] === "" && n.length > 1), t);
		},
		getConflictingClassGroupIds: (e, t) => {
			if (t) {
				let t = r[e], i = n[e];
				return t ? i ? ag(i, t) : t : i || cg;
			}
			return n[e] || cg;
		}
	};
}, dg = (e, t, n) => {
	if (e.length - t === 0) return n.classGroupId;
	let r = e[t], i = n.nextPart.get(r);
	if (i) {
		let n = dg(e, t + 1, i);
		if (n) return n;
	}
	let a = n.validators;
	if (a === null) return;
	let o = t === 0 ? e.join(sg) : e.slice(t).join(sg), s = a.length;
	for (let e = 0; e < s; e++) {
		let t = a[e];
		if (t.validator(o)) return t.classGroupId;
	}
}, fg = (e) => e.slice(1, -1).indexOf(":") === -1 ? void 0 : (() => {
	let t = e.slice(1, -1), n = t.indexOf(":"), r = t.slice(0, n);
	return r ? lg + r : void 0;
})(), pg = (e) => {
	let { theme: t, classGroups: n } = e;
	return mg(n, t);
}, mg = (e, t) => {
	let n = og();
	for (let r in e) hg(e[r], n, r, t);
	return n;
}, hg = (e, t, n, r) => {
	let i = e.length;
	for (let a = 0; a < i; a++) gg(e[a], t, n, r);
}, gg = (e, t, n, r) => {
	typeof e == "string" ? _g(e, t, n) : typeof e == "function" ? e_(e, t, n, r) : t_(e, t, n, r);
}, _g = (e, t, n) => {
	let r = e === "" ? t : n_(t, e);
	r.classGroupId = n;
}, e_ = (e, t, n, r) => {
	r_(e) ? hg(e(r), t, n, r) : (t.validators === null && (t.validators = []), t.validators.push({
		classGroupId: n,
		validator: e
	}));
}, t_ = (e, t, n, r) => {
	let i = Object.entries(e), a = i.length;
	for (let e = 0; e < a; e++) {
		let [a, o] = i[e];
		hg(o, n_(t, a), n, r);
	}
}, n_ = (e, t) => {
	let n = e, r = t.split(sg), i = r.length;
	for (let e = 0; e < i; e++) {
		let t = r[e], i = n.nextPart.get(t);
		i || (i = og(), n.nextPart.set(t, i)), n = i;
	}
	return n;
}, r_ = (e) => "isThemeGetter" in e && e.isThemeGetter === !0, i_ = (e) => {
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
}, a_ = "!", o_ = ":", s_ = [], c_ = (e, t, n, r, i) => ({
	modifiers: e,
	hasImportantModifier: t,
	baseClassName: n,
	maybePostfixModifierPosition: r,
	isExternal: i
}), l_ = (e) => {
	let { prefix: t, experimentalParseClassName: n } = e, r = (e) => {
		let t = [], n = 0, r = 0, i = 0, a, o = e.length;
		for (let s = 0; s < o; s++) {
			let c = e[s];
			if (n === 0 && r === 0) {
				if (c === o_) {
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
		s.endsWith(a_) ? (c = s.slice(0, -1), l = !0) : s.startsWith(a_) && (c = s.slice(1), l = !0);
		let u = l && s.startsWith(a_) ? 1 : 0, d = a && a > i ? a - i - u : void 0;
		return c_(t, l, c, d);
	};
	if (t) {
		let e = t + o_, n = r;
		r = (t) => t.startsWith(e) ? n(t.slice(e.length)) : c_(s_, !1, t, void 0, !0);
	}
	if (n) {
		let e = r;
		r = (t) => n({
			className: t,
			parseClassName: e
		});
	}
	return r;
}, u_ = (e) => {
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
}, d_ = (e) => {
	let t = Object.create(null), n = e.postfixLookupClassGroups;
	if (n) for (let e = 0; e < n.length; e++) t[n[e]] = !0;
	return t;
}, f_ = /\s+/, p_ = (e, t) => {
	let { parseClassName: n, getClassGroupId: r, getConflictingClassGroupIds: i, sortModifiers: a, postfixLookupClassGroupIds: o } = t, s = [], c = e.trim().split(f_), l = "";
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
		let _ = d.length === 0 ? "" : d.length === 1 ? d[0] : a(d).join(":"), v = f ? _ + a_ : _, y = v + g;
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
}, m_ = (...e) => {
	let t = 0, n, r, i = "";
	for (; t < e.length;) (n = e[t++]) && (r = h_(n)) && (i && (i += " "), i += r);
	return i;
}, h_ = (e) => {
	if (typeof e == "string") return e;
	let t, n = "";
	for (let r = 0; r < e.length; r++) e[r] && (t = h_(e[r])) && (n && (n += " "), n += t);
	return n;
}, g_ = (e, ...t) => {
	let n, r, i, a, o = (o) => (n = ((e) => ({
		cache: i_(e.cacheSize),
		parseClassName: l_(e),
		sortModifiers: u_(e),
		postfixLookupClassGroupIds: d_(e),
		...ug(e)
	}))(t.reduce((e, t) => t(e), e())), r = n.cache.get, i = n.cache.set, a = s, s(o)), s = (e) => {
		let t = r(e);
		if (t) return t;
		let a = p_(e, n);
		return i(e, a), a;
	};
	return a = o, (...e) => a(m_(...e));
}, __ = [], X = (e) => {
	let t = (t) => t[e] || __;
	return t.isThemeGetter = !0, t.themeKey = e, t;
}, e1 = /^\[(?:(\w[\w-]*):)?(.+)\]$/i, t1 = /^\((?:(\w[\w-]*):)?(.+)\)$/i, n1 = /^\d+(?:\.\d+)?\/\d+(?:\.\d+)?$/, r1 = /^(\d+(\.\d+)?)?(xs|sm|md|lg|xl)$/, i1 = /\d+(%|px|r?em|[sdl]?v([hwib]|min|max)|pt|pc|in|cm|mm|Q|cap|ch|ex|r?lh|cq(w|h|i|b|min|max))|\b(calc|min|max|clamp)\(.+\)|^--spacing\(.+\)|^0$/, a1 = /^[+-]?(?:\d*\.)?\d+(?:[eE][+-]?\d+)?(?:r?ic|r(?:cap|ch|ex))$/, o1 = /^(rgba?|hsla?|hwb|(ok)?(lab|lch)|color-mix|color|light-dark|contrast-color|device-cmyk|--alpha)\(.+\)$/i, s1 = /^(?:_*[+-]?(?:\d|\.\d)|[\w-]+\(|_*(?:inherit|initial|revert(?:-layer)?|unset)_*$)/i, c1 = /^(inset_)?-?((\d+)?\.?(\d+)[a-z]+|0)_-?((\d+)?\.?(\d+)[a-z]+|0)/, l1 = /^(url|image|image-set|cross-fade|element|(repeating-)?(linear|radial|conic)-gradient)\(.+\)$/, u1 = (e) => n1.test(e), Z = (e) => !!e && !Number.isNaN(Number(e)), d1 = (e) => !!e && Number.isInteger(Number(e)), f1 = (e) => e.endsWith("%") && Z(e.slice(0, -1)), p1 = (e) => r1.test(e), m1 = () => !0, h1 = (e) => (i1.test(e) || a1.test(e)) && !o1.test(e), g1 = (e) => s1.test(e) && !o1.test(e), _1 = () => !1, e0 = (e) => c1.test(e), t0 = (e) => l1.test(e), n0 = (e) => !Q(e) && !$(e), r0 = (e) => e.startsWith("@container") && (e[10] === "/" && e[11] !== void 0 || e[11] === "s" && e[16] !== void 0 && e.startsWith("-size/", 10) || e[11] === "n" && e[18] !== void 0 && e.startsWith("-normal/", 10)), i0 = (e) => rv(e, sv, _1), Q = (e) => e1.test(e), a0 = (e) => rv(e, cv, h1), o0 = (e) => rv(e, lv, g1), s0 = (e) => rv(e, uv, Z), c0 = (e) => rv(e, fv, m1), l0 = (e) => rv(e, dv, _1), u0 = (e) => rv(e, av, _1), d0 = (e) => rv(e, ov, t0), f0 = (e) => rv(e, pv, e0), $ = (e) => t1.test(e), p0 = (e) => iv(e, cv), m0 = (e) => iv(e, lv, !0), h0 = (e) => iv(e, dv), g0 = (e) => iv(e, av), _0 = (e) => iv(e, sv), ev = (e) => iv(e, ov), tv = (e) => iv(e, pv, !0), nv = (e) => iv(e, fv, !0), rv = (e, t, n) => {
	let r = e1.exec(e);
	return r ? r[1] ? t(r[1]) : n(r[2]) : !1;
}, iv = (e, t, n = !1) => {
	let r = t1.exec(e);
	return r ? r[1] ? t(r[1]) : n : !1;
}, av = (e) => e === "position" || e === "percentage", ov = (e) => e === "image" || e === "url", sv = (e) => e === "length" || e === "size" || e === "bg-size", cv = (e) => e === "length", lv = (e) => e !== "color", uv = (e) => e === "number", dv = (e) => e === "family-name", fv = (e) => e === "number" || e === "weight", pv = (e) => e === "shadow", mv = /*#__PURE__*/ g_(() => {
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
	], S = () => [
		"auto",
		"hidden",
		"clip",
		"visible",
		"scroll"
	], ee = () => [
		"auto",
		"contain",
		"none"
	], C = () => [
		$,
		Q,
		c
	], w = () => [
		u1,
		"full",
		"auto",
		...C()
	], te = () => [
		d1,
		"none",
		"subgrid",
		$,
		Q
	], T = () => [
		"auto",
		{ span: [
			"full",
			d1,
			$,
			Q
		] },
		d1,
		$,
		Q
	], ne = () => [
		d1,
		"auto",
		$,
		Q
	], re = () => [
		"auto",
		"min",
		"max",
		"fr",
		Z,
		$,
		Q
	], ie = () => [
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
	], E = () => [
		"start",
		"end",
		"center",
		"stretch",
		"center-safe",
		"end-safe"
	], D = () => ["auto", ...C()], ae = () => [
		u1,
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
	], O = () => [
		s,
		u1,
		"screen",
		"full",
		"dvw",
		"lvw",
		"svw",
		"min",
		"max",
		"fit",
		...C()
	], oe = () => [
		u1,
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
	], k = () => [
		e,
		$,
		Q
	], se = () => [
		...b(),
		g0,
		u0,
		{ position: [$, Q] }
	], ce = () => ["no-repeat", { repeat: [
		"",
		"x",
		"y",
		"space",
		"round"
	] }], le = () => [
		"auto",
		"cover",
		"contain",
		_0,
		i0,
		{ size: [$, Q] }
	], ue = () => [
		f1,
		p0,
		a0
	], A = () => [
		"",
		"none",
		"full",
		l,
		$,
		Q
	], j = () => [
		"",
		Z,
		p0,
		a0
	], de = () => [
		"solid",
		"dashed",
		"dotted",
		"double"
	], fe = () => [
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
	], M = () => [
		Z,
		f1,
		m0,
		o0
	], pe = () => [
		"",
		"none",
		m,
		$,
		Q
	], N = () => [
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
	], P = () => [
		u1,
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
			blur: [p1],
			breakpoint: [p1],
			color: [m1],
			container: [p1],
			"drop-shadow": [p1],
			ease: [
				"in",
				"out",
				"in-out"
			],
			font: [n0],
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
			"inset-shadow": [p1],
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
			radius: [p1],
			shadow: [p1],
			spacing: ["px", Z],
			text: [p1],
			"text-shadow": [p1],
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
				u1,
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
			"container-named": [r0],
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
			overflow: [{ overflow: S() }],
			"overflow-x": [{ "overflow-x": S() }],
			"overflow-y": [{ "overflow-y": S() }],
			overscroll: [{ overscroll: ee() }],
			"overscroll-x": [{ "overscroll-x": ee() }],
			"overscroll-y": [{ "overscroll-y": ee() }],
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
				d1,
				"auto",
				$,
				Q
			] }],
			basis: [{ basis: [
				u1,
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
				u1,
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
				d1,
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
			"auto-cols": [{ "auto-cols": re() }],
			"auto-rows": [{ "auto-rows": re() }],
			gap: [{ gap: C() }],
			"gap-x": [{ "gap-x": C() }],
			"gap-y": [{ "gap-y": C() }],
			"justify-content": [{ justify: [...ie(), "normal"] }],
			"justify-items": [{ "justify-items": [...E(), "normal"] }],
			"justify-self": [{ "justify-self": ["auto", ...E()] }],
			"align-content": [{ content: ["normal", ...ie()] }],
			"align-items": [{ items: [...E(), { baseline: ["", "last"] }] }],
			"align-self": [{ self: [
				"auto",
				...E(),
				{ baseline: ["", "last"] }
			] }],
			"place-content": [{ "place-content": ie() }],
			"place-items": [{ "place-items": [...E(), "baseline"] }],
			"place-self": [{ "place-self": ["auto", ...E()] }],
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
			m: [{ m: D() }],
			mx: [{ mx: D() }],
			my: [{ my: D() }],
			ms: [{ ms: D() }],
			me: [{ me: D() }],
			mbs: [{ mbs: D() }],
			mbe: [{ mbe: D() }],
			mt: [{ mt: D() }],
			mr: [{ mr: D() }],
			mb: [{ mb: D() }],
			ml: [{ ml: D() }],
			"space-x": [{ "space-x": C() }],
			"space-x-reverse": ["space-x-reverse"],
			"space-y": [{ "space-y": C() }],
			"space-y-reverse": ["space-y-reverse"],
			size: [{ size: ae() }],
			"inline-size": [{ inline: ["auto", ...O()] }],
			"min-inline-size": [{ "min-inline": ["auto", ...O()] }],
			"max-inline-size": [{ "max-inline": ["none", ...O()] }],
			"block-size": [{ block: ["auto", ...oe()] }],
			"min-block-size": [{ "min-block": ["auto", ...oe()] }],
			"max-block-size": [{ "max-block": ["none", ...oe()] }],
			w: [{ w: [
				s,
				"screen",
				...ae()
			] }],
			"min-w": [{ "min-w": [
				s,
				"screen",
				"none",
				...ae()
			] }],
			"max-w": [{ "max-w": [
				s,
				"screen",
				"none",
				"prose",
				{ screen: [o] },
				...ae()
			] }],
			h: [{ h: [
				"screen",
				"lh",
				...ae()
			] }],
			"min-h": [{ "min-h": [
				"screen",
				"lh",
				"none",
				...ae()
			] }],
			"max-h": [{ "max-h": [
				"screen",
				"lh",
				"none",
				...ae()
			] }],
			"font-size": [{ text: [
				"base",
				n,
				p0,
				a0
			] }],
			"font-smoothing": ["antialiased", "subpixel-antialiased"],
			"font-style": ["italic", "not-italic"],
			"font-weight": [{ font: [
				r,
				nv,
				c0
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
				f1,
				$,
				Q
			] }],
			"font-family": [{ font: [
				h0,
				l0,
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
			"placeholder-color": [{ placeholder: k() }],
			"text-color": [{ text: k() }],
			"text-decoration": [
				"underline",
				"overline",
				"line-through",
				"no-underline"
			],
			"text-decoration-style": [{ decoration: [...de(), "wavy"] }],
			"text-decoration-thickness": [{ decoration: [
				Z,
				"from-font",
				"auto",
				p0,
				g0,
				a0
			] }],
			"text-decoration-color": [{ decoration: k() }],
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
				d1,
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
			"bg-position": [{ bg: se() }],
			"bg-repeat": [{ bg: ce() }],
			"bg-size": [{ bg: le() }],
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
						d1,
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
						d1,
						$,
						Q
					]
				},
				ev,
				d0
			] }],
			"bg-color": [{ bg: k() }],
			"gradient-from-pos": [{ from: ue() }],
			"gradient-via-pos": [{ via: ue() }],
			"gradient-to-pos": [{ to: ue() }],
			"gradient-from": [{ from: k() }],
			"gradient-via": [{ via: k() }],
			"gradient-to": [{ to: k() }],
			rounded: [{ rounded: A() }],
			"rounded-s": [{ "rounded-s": A() }],
			"rounded-e": [{ "rounded-e": A() }],
			"rounded-t": [{ "rounded-t": A() }],
			"rounded-r": [{ "rounded-r": A() }],
			"rounded-b": [{ "rounded-b": A() }],
			"rounded-l": [{ "rounded-l": A() }],
			"rounded-ss": [{ "rounded-ss": A() }],
			"rounded-se": [{ "rounded-se": A() }],
			"rounded-ee": [{ "rounded-ee": A() }],
			"rounded-es": [{ "rounded-es": A() }],
			"rounded-tl": [{ "rounded-tl": A() }],
			"rounded-tr": [{ "rounded-tr": A() }],
			"rounded-br": [{ "rounded-br": A() }],
			"rounded-bl": [{ "rounded-bl": A() }],
			"border-w": [{ border: j() }],
			"border-w-x": [{ "border-x": j() }],
			"border-w-y": [{ "border-y": j() }],
			"border-w-s": [{ "border-s": j() }],
			"border-w-e": [{ "border-e": j() }],
			"border-w-bs": [{ "border-bs": j() }],
			"border-w-be": [{ "border-be": j() }],
			"border-w-t": [{ "border-t": j() }],
			"border-w-r": [{ "border-r": j() }],
			"border-w-b": [{ "border-b": j() }],
			"border-w-l": [{ "border-l": j() }],
			"divide-x": [{ "divide-x": j() }],
			"divide-x-reverse": ["divide-x-reverse"],
			"divide-y": [{ "divide-y": j() }],
			"divide-y-reverse": ["divide-y-reverse"],
			"border-style": [{ border: [
				...de(),
				"hidden",
				"none"
			] }],
			"divide-style": [{ divide: [
				...de(),
				"hidden",
				"none"
			] }],
			"border-color": [{ border: k() }],
			"border-color-x": [{ "border-x": k() }],
			"border-color-y": [{ "border-y": k() }],
			"border-color-s": [{ "border-s": k() }],
			"border-color-e": [{ "border-e": k() }],
			"border-color-bs": [{ "border-bs": k() }],
			"border-color-be": [{ "border-be": k() }],
			"border-color-t": [{ "border-t": k() }],
			"border-color-r": [{ "border-r": k() }],
			"border-color-b": [{ "border-b": k() }],
			"border-color-l": [{ "border-l": k() }],
			"divide-color": [{ divide: k() }],
			"outline-style": [{ outline: [
				...de(),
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
				p0,
				a0
			] }],
			"outline-color": [{ outline: k() }],
			shadow: [{ shadow: [
				"",
				"inner",
				"none",
				u,
				tv,
				f0
			] }],
			"shadow-color": [{ shadow: k() }],
			"inset-shadow": [{ "inset-shadow": [
				"none",
				d,
				tv,
				f0
			] }],
			"inset-shadow-color": [{ "inset-shadow": k() }],
			"ring-w": [{ ring: j() }],
			"ring-w-inset": ["ring-inset"],
			"ring-color": [{ ring: k() }],
			"ring-offset-w": [{ "ring-offset": [Z, a0] }],
			"ring-offset-color": [{ "ring-offset": k() }],
			"inset-ring-w": [{ "inset-ring": j() }],
			"inset-ring-color": [{ "inset-ring": k() }],
			"text-shadow": [{ "text-shadow": [
				"none",
				f,
				tv,
				f0
			] }],
			"text-shadow-color": [{ "text-shadow": k() }],
			opacity: [{ opacity: [
				Z,
				$,
				Q
			] }],
			"mix-blend": [{ "mix-blend": [
				...fe(),
				"plus-darker",
				"plus-lighter"
			] }],
			"bg-blend": [{ "bg-blend": fe() }],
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
			"mask-image-linear-from-pos": [{ "mask-linear-from": M() }],
			"mask-image-linear-to-pos": [{ "mask-linear-to": M() }],
			"mask-image-linear-from-color": [{ "mask-linear-from": k() }],
			"mask-image-linear-to-color": [{ "mask-linear-to": k() }],
			"mask-image-t-from-pos": [{ "mask-t-from": M() }],
			"mask-image-t-to-pos": [{ "mask-t-to": M() }],
			"mask-image-t-from-color": [{ "mask-t-from": k() }],
			"mask-image-t-to-color": [{ "mask-t-to": k() }],
			"mask-image-r-from-pos": [{ "mask-r-from": M() }],
			"mask-image-r-to-pos": [{ "mask-r-to": M() }],
			"mask-image-r-from-color": [{ "mask-r-from": k() }],
			"mask-image-r-to-color": [{ "mask-r-to": k() }],
			"mask-image-b-from-pos": [{ "mask-b-from": M() }],
			"mask-image-b-to-pos": [{ "mask-b-to": M() }],
			"mask-image-b-from-color": [{ "mask-b-from": k() }],
			"mask-image-b-to-color": [{ "mask-b-to": k() }],
			"mask-image-l-from-pos": [{ "mask-l-from": M() }],
			"mask-image-l-to-pos": [{ "mask-l-to": M() }],
			"mask-image-l-from-color": [{ "mask-l-from": k() }],
			"mask-image-l-to-color": [{ "mask-l-to": k() }],
			"mask-image-x-from-pos": [{ "mask-x-from": M() }],
			"mask-image-x-to-pos": [{ "mask-x-to": M() }],
			"mask-image-x-from-color": [{ "mask-x-from": k() }],
			"mask-image-x-to-color": [{ "mask-x-to": k() }],
			"mask-image-y-from-pos": [{ "mask-y-from": M() }],
			"mask-image-y-to-pos": [{ "mask-y-to": M() }],
			"mask-image-y-from-color": [{ "mask-y-from": k() }],
			"mask-image-y-to-color": [{ "mask-y-to": k() }],
			"mask-image-radial": [{ "mask-radial": [$, Q] }],
			"mask-image-radial-from-pos": [{ "mask-radial-from": M() }],
			"mask-image-radial-to-pos": [{ "mask-radial-to": M() }],
			"mask-image-radial-from-color": [{ "mask-radial-from": k() }],
			"mask-image-radial-to-color": [{ "mask-radial-to": k() }],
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
			"mask-image-conic-from-pos": [{ "mask-conic-from": M() }],
			"mask-image-conic-to-pos": [{ "mask-conic-to": M() }],
			"mask-image-conic-from-color": [{ "mask-conic-from": k() }],
			"mask-image-conic-to-color": [{ "mask-conic-to": k() }],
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
			"mask-position": [{ mask: se() }],
			"mask-repeat": [{ mask: ce() }],
			"mask-size": [{ mask: le() }],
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
			blur: [{ blur: pe() }],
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
				tv,
				f0
			] }],
			"drop-shadow-color": [{ "drop-shadow": k() }],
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
			"backdrop-blur": [{ "backdrop-blur": pe() }],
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
			rotate: [{ rotate: N() }],
			"rotate-x": [{ "rotate-x": N() }],
			"rotate-y": [{ "rotate-y": N() }],
			"rotate-z": [{ "rotate-z": N() }],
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
			translate: [{ translate: P() }],
			"translate-x": [{ "translate-x": P() }],
			"translate-y": [{ "translate-y": P() }],
			"translate-z": [{ "translate-z": P() }],
			"translate-none": ["translate-none"],
			"translate-3d": ["translate-3d"],
			zoom: [{ zoom: [
				d1,
				$,
				Q
			] }],
			accent: [{ accent: k() }],
			appearance: [{ appearance: ["none", "auto"] }],
			"caret-color": [{ caret: k() }],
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
			"scrollbar-thumb-color": [{ "scrollbar-thumb": k() }],
			"scrollbar-track-color": [{ "scrollbar-track": k() }],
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
			fill: [{ fill: ["none", ...k()] }],
			"stroke-w": [{ stroke: [
				Z,
				p0,
				a0,
				s0
			] }],
			stroke: [{ stroke: ["none", ...k()] }],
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
function hv(...e) {
	return mv(eg(e));
}
// src/components/ui/Button.vue?vue&type=script&setup=true&lang.ts
var gv = ["disabled"], 
// src/components/ui/Button.vue
_v = /*@__PURE__*/ uc({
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
		let n = e, r = t, i = mh(() => hv(ig({
			variant: n.variant,
			size: n.size
		}), n.disabled && "pointer-events-none opacity-50", n.class));
		function a(e) {
			n.disabled || r("click", e);
		}
		return (t, n) => (mp(), tm("button", {
			type: "button",
			class: pe(i.value),
			disabled: e.disabled,
			onClick: a
		}, [ru(t.$slots, "default")], 10, gv));
	}
}), 
// src/components/ui/badge.variants.ts
ey = rg("inline-flex items-center rounded-full font-semibold leading-tight transition-all duration-200 ease-in-out h-fit", {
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
ty = /*@__PURE__*/ uc({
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
		let t = e, n = mh(() => ey({
			variant: t.variant,
			size: t.size
		}));
		return (e, r) => (mp(), tm("span", { class: pe([n.value, t.class]) }, [ru(e.$slots, "default")], 2));
	}
}), 
// src/graphql-client.ts
ny = class extends Error {
	errors;
	constructor(e, t) {
		super(e), this.errors = t;
	}
}, ry = null;
async function iy(e, t) {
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
	if (r.errors?.length) throw new ny(r.errors[0]?.message ?? "GraphQL error", r.errors);
	return r.data;
}
var ay = (e) => new Promise((t) => setTimeout(t, e));
function oy(e) {
	let t = e.replace(/^\s*(?:#[^\n]*\n\s*)*/, "");
	return t.startsWith("query") || t.startsWith("{");
}
async function sy(e, t) {
	await (window.csrf_token ? Promise.resolve() : ry ??= new Promise((e) => {
		let t = Date.now() + 2e3, n = () => {
			window.csrf_token || Date.now() >= t ? e() : setTimeout(n, 20);
		};
		n();
	}));
	try {
		return await iy(e, t);
	} catch (n) {
		if (n instanceof ny || !oy(e)) throw n;
		return await ay(300), iy(e, t);
	}
}
export { h as $, nu as A, ga as B, hm as C, fl as D, ul as E, fs as F, re as G, la as H, B as I, u as J, D as K, hi as L, sd as M, ec as N, mp as O, ds as P, d as Q, aa as R, hs as S, pl as T, sa as U, pa as V, ca as W, he as X, E as Y, oe as Z, J as _, K as a, g as at, th as b, cm as c, tt as ct, nm as d, A as dt, o as et, dm as f, it as ft, lm as g, um as h, hv as i, me as it, ru as j, ms as k, mh as l, se as lt, np as m, n as mt, ty as n, ee as nt, G as o, _ as ot, tm as p, ae as pt, s as q, _v as r, p as rt, lo as s, et as st, sy as t, a as tt, sm as u, pe as ut, el as v, ts as w, hh as x, uc as y, z };
