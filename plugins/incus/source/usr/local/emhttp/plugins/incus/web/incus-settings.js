import { $ as R, A, B as na, C as u, D as i, E as a, F as o, G as s, H as c, I as l, J, K as d, L as f, M, N as ee, O as m, P as h, Q as g, R as b, S as te, T as ne, U as re, V as ie, W as v, X as ae, Y as P, Z as oe, _, a as x, at as se, b as ce, c as le, ct as ue, d as S, dt as de, et as fe, f as C, ft as w, g as T, h as pe, i as me, it as he, j as ge, k as _e, l as E, lt as et, m as tt, mt as nt, n as rt, nt as it, o as D, ot as at, p, pt as ot, q as st, r as k, rt as ct, s as lt, st as ut, t as H, tt as dt, u as j, ut as O, v as ft, w as N, x as pt, y, z } from "./incus-settings-graphql-client-CPeJVED5.js";
// node_modules/@vue/runtime-dom/dist/runtime-dom.esm-bundler.js
var mt = void 0, ht = typeof window < "u" && window.trustedTypes;
if (ht) try {
	mt = /* @__PURE__ */ ht.createPolicy("vue", { createHTML: (e) => e });
} catch {}
var gt = mt ? (e) => mt.createHTML(e) : (e) => e, _t = "http://www.w3.org/2000/svg", en = "http://www.w3.org/1998/Math/MathML", I = typeof document < "u" ? document : null, L = I && /* @__PURE__ */ I.createElement("template"), e = {
	insert: (e, t, n) => {
		t.insertBefore(e, n || null);
	},
	remove: (e) => {
		let t = e.parentNode;
		t && t.removeChild(e);
	},
	createElement: (e, t, n, r) => {
		let i = t === "svg" ? I.createElementNS(_t, e) : t === "mathml" ? I.createElementNS(en, e) : n ? I.createElement(e, { is: n }) : I.createElement(e);
		return e === "select" && r && r.multiple != null && i.setAttribute("multiple", r.multiple), i;
	},
	createText: (e) => I.createTextNode(e),
	createComment: (e) => I.createComment(e),
	setText: (e, t) => {
		e.nodeValue = t;
	},
	setElementText: (e, t) => {
		e.textContent = t;
	},
	parentNode: (e) => e.parentNode,
	nextSibling: (e) => e.nextSibling,
	querySelector: (e) => I.querySelector(e),
	setScopeId(e, t) {
		e.setAttribute(t, "");
	},
	insertStaticContent(e, t, n, r, i, a) {
		let o = n ? n.previousSibling : t.lastChild;
		if (i && (i === a || i.nextSibling)) for (; t.insertBefore(i.cloneNode(!0), n), i !== a && (i = i.nextSibling););
		else {
			L.innerHTML = gt(r === "svg" ? `<svg>${e}</svg>` : r === "mathml" ? `<math>${e}</math>` : e);
			let i = L.content;
			if (r === "svg" || r === "mathml") {
				let e = i.firstChild;
				for (; e.firstChild;) i.appendChild(e.firstChild);
				i.removeChild(e);
			}
			t.insertBefore(i, n);
		}
		return [o ? o.nextSibling : t.firstChild, n ? n.previousSibling : t.lastChild];
	}
}, F = /* @__PURE__ */ Symbol("_vtc"), tn = /* @__PURE__ */ Symbol("_vod"), B = /* @__PURE__ */ Symbol("_vsh"), nn = /* @__PURE__ */ Symbol(""), rn = /(?:^|;)\s*display\s*:/, an = /\s*!important$/;
function on(e, t, n) {
	if (g(n)) n.forEach((n) => on(e, t, n));
	else if (n ??= "", t.startsWith("--")) an.test(n) ? e.setProperty(t, n.replace(an, ""), "important") : e.setProperty(t, n);
	else {
		let r = function(e, t) {
			let n = cn[t];
			if (n) return n;
			let r = s(t);
			if (r !== "filter" && r in e) return cn[t] = r;
			r = d(r);
			for (let n = 0; n < sn.length; n++) {
				let i = sn[n] + r;
				if (i in e) return cn[t] = i;
			}
			return t;
		}(e, t);
		an.test(n) ? e.setProperty(P(r), n.replace(an, ""), "important") : e[r] = n;
	}
}
var sn = [
	"Webkit",
	"Moz",
	"ms"
], cn = {};
function ln(e, t, n, r) {
	return e.tagName === "TEXTAREA" && (t === "width" || t === "height") && se(r) && n === r;
}
var un = "http://www.w3.org/1999/xlink";
function dn(e, t, n, r, i, a = he(t)) {
	r && t.startsWith("xlink:") ? n == null ? e.removeAttributeNS(un, t.slice(6, t.length)) : e.setAttributeNS(un, t, n) : n == null || a && !ae(n) ? e.removeAttribute(t) : e.setAttribute(t, a ? "" : at(n) ? String(n) : n);
}
function fn(e, t, n, r, i) {
	if (t === "innerHTML" || t === "textContent") {
		n != null && (e[t] = t === "innerHTML" ? gt(n) : n);
		return;
	}
	let a = e.tagName;
	if (t === "value" && a !== "PROGRESS" && !a.includes("-")) {
		let r = a === "OPTION" ? e.getAttribute("value") || "" : e.value, i = n == null ? e.type === "checkbox" ? "on" : "" : String(n);
		r === i && "_value" in e || (e.value = i), n ?? e.removeAttribute(t), e._value = n;
		return;
	}
	let o = !1;
	if (n === "" || n == null) {
		let r = typeof e[t];
		r === "boolean" ? n = ae(n) : n == null && r === "string" ? (n = "", o = !0) : r === "number" && (n = 0, o = !0);
	}
	try {
		e[t] = n;
	} catch {}
	o && e.removeAttribute(i || t);
}
function V(e, t, n, r) {
	e.addEventListener(t, n, r);
}
var pn = /* @__PURE__ */ Symbol("_vei");
function mn(e, t, n, r, i = null) {
	let a = e[pn] || (e[pn] = {}), o = a[t];
	if (r && o) o.value = r;
	else {
		let [n, s] = function(e) {
			let t, n;
			for (; (n = e.match(hn)) && !gn.test(e);) t ||= {}, e = e.slice(0, e.length - n[1].length), t[n[1].toLowerCase()] = !0;
			return [e[2] === ":" ? e.slice(3) : P(e.slice(2)), t];
		}(t);
		r ? V(e, n, a[t] = function(e, t) {
			let n = (e) => {
				if (!e._vts) e._vts = Date.now();
				else if (e._vts <= n.attached) return;
				let r = n.value;
				if (g(r)) {
					let n = e.stopImmediatePropagation;
					e.stopImmediatePropagation = () => {
						n.call(e), e._stopped = !0;
					};
					let i = r.slice(), a = [e];
					for (let n = 0; n < i.length && !e._stopped; n++) {
						let e = i[n];
						e && lt(e, t, 5, a);
					}
				} else lt(r, t, 5, [e]);
			};
			return n.value = e, n.attached = tr(), n;
		}(r, i), s) : o && (function(e, t, n, r) {
			e.removeEventListener(t, n, r);
		}(e, n, o, s), a[t] = void 0);
	}
}
var hn = /(Once|Passive|Capture)$/, gn = /^on:?(?:Once|Passive|Capture)$/, _n = 0, er = /* @__PURE__ */ Promise.resolve(), tr = () => _n ||= (er.then(() => _n = 0), Date.now()), nr = (e) => e.charCodeAt(0) === 111 && e.charCodeAt(1) === 110 && e.charCodeAt(2) > 96 && e.charCodeAt(2) < 123, t = (e, t, n, r, i, a) => {
	let o = i === "svg";
	t === "class" ? function(e, t, n) {
		let r = e[F];
		r && (t = (t ? [t, ...r] : [...r]).join(" ")), t == null ? e.removeAttribute("class") : n ? e.setAttribute("class", t) : e.className = t;
	}(e, r, o) : t === "style" ? function(e, t, n) {
		let r = e.style, i = se(n), a = !1;
		if (n && !i) {
			if (t) {
				if (se(t)) for (let e of t.split(";")) {
					let t = e.slice(0, e.indexOf(":")).trim();
					n[t] ?? on(r, t, "");
				}
				else for (let e in t) n[e] ?? on(r, e, "");
			}
			for (let i in n) {
				i === "display" && (a = !0);
				let o = n[i];
				o == null ? on(r, i, "") : ln(e, i, !se(t) && t ? t[i] : void 0, o) || on(r, i, o);
			}
		} else if (i) {
			if (t !== n) {
				let e = r[nn];
				e && (n += ";" + e), r.cssText = n, a = rn.test(n);
			}
		} else t && e.removeAttribute("style");
		tn in e && (i && t === n || (e[tn] = a ? r.display : ""), e[B] && (r.display = "none"));
	}(e, n, r) : dt(t) ? fe(t) || mn(e, t, n, r, a) : (t[0] === "." ? (t = t.slice(1), 1) : t[0] === "^" ? (t = t.slice(1), 0) : function(e, t, n, r) {
		if (r) return !!(t === "innerHTML" || t === "textContent" || t in e && nr(t) && R(n));
		if (t === "spellcheck" || t === "draggable" || t === "translate" || t === "autocorrect" || t === "sandbox" && e.tagName === "IFRAME" || t === "form" || t === "list" && e.tagName === "INPUT" || t === "type" && e.tagName === "TEXTAREA") return !1;
		if (t === "width" || t === "height") {
			let t = e.tagName;
			if (t === "IMG" || t === "VIDEO" || t === "CANVAS" || t === "SOURCE") return !1;
		}
		return nr(t) && se(n) ? !1 : t in e;
	}(e, t, r, o)) ? (fn(e, t, r), e.tagName.includes("-") || t !== "value" && t !== "checked" && t !== "selected" || dn(e, t, r, o, a, t !== "value")) : e._isVueCE && (function(e, t) {
		let n = e._def.props;
		if (!n) return !1;
		let r = s(t);
		return Array.isArray(n) ? n.some((e) => s(e) === r) : Object.keys(n).some((e) => s(e) === r);
	}(e, t) || e._def.__asyncLoader && (/[A-Z]/.test(t) || !se(r))) ? fn(e, s(t), r, a, t) : (t === "true-value" ? e._trueValue = r : t === "false-value" && (e._falseValue = r), dn(e, t, r, o));
}, rr = {}, ir = typeof HTMLElement < "u" ? HTMLElement : class {}, ar = class e extends ir {
	constructor(e, t = {}, n = ui) {
		super(), this._def = e, this._props = t, this._createApp = n, this._isVueCE = !0, this._instance = null, this._app = null, this._nonce = this._def.nonce, this._connected = !1, this._resolved = !1, this._patching = !1, this._dirty = !1, this._numberProps = null, this._styleChildren = /* @__PURE__ */ new WeakSet(), this._styleAnchors = /* @__PURE__ */ new WeakMap(), this._ob = null, this.shadowRoot && n !== ui ? this._root = this.shadowRoot : e.shadowRoot === !1 ? this._root = this : (this.attachShadow(st({}, e.shadowRootOptions, { mode: "open" })), this._root = this.shadowRoot);
	}
	connectedCallback() {
		if (!this.isConnected) return;
		!this.shadowRoot && !this._resolved && this._parseSlots(), this._connected = !0;
		let t = this;
		for (; t &&= t.assignedSlot || t.parentNode || t.host;) if (t instanceof e) {
			this._parent = t;
			break;
		}
		this._instance || (this._resolved ? this._mount(this._def) : t && t._pendingResolve ? this._pendingResolve = t._pendingResolve.then(() => {
			if (this._pendingResolve = void 0, this.isConnected) return this._resolveDef();
		}) : this._resolveDef());
	}
	_setParent(e = this._parent) {
		e && (this._instance.parent = e._instance, this._inheritParentContext(e));
	}
	_inheritParentContext(e = this._parent) {
		e && this._app && Object.setPrototypeOf(this._app._context.provides, e._instance.provides);
	}
	disconnectedCallback() {
		this._connected = !1, N(() => {
			this._connected || (this._ob &&= (this._ob.disconnect(), null), this._app && this._app.unmount(), this._instance && (this._instance.ce = void 0), this._app = this._instance = null, this._teleportTargets &&= (this._teleportTargets.clear(), void 0));
		});
	}
	_processMutations(e) {
		for (let t of e) this._setAttr(t.attributeName);
	}
	_resolveDef() {
		if (this._pendingResolve) return this._pendingResolve;
		for (let e = 0; e < this.attributes.length; e++) this._setAttr(this.attributes[e].name);
		this._ob = new MutationObserver(this._processMutations.bind(this)), this._ob.observe(this, { attributes: !0 });
		let e = (e, t = !1) => {
			this._resolved = !0, this._pendingResolve = void 0;
			let { props: n, styles: r } = e, i;
			if (n && !g(n)) for (let e in n) {
				let t = n[e];
				(t === Number || t && t.type === Number) && (e in this._props && (this._props[e] = nt(this._props[e])), (i ||= /* @__PURE__ */ Object.create(null))[s(e)] = !0);
			}
			this._numberProps = i, this._resolveProps(e), this.shadowRoot && this._applyStyles(r), this._connected && this._mount(e);
		}, t = this._def.__asyncLoader;
		if (t) return this._pendingResolve = t().then((t) => {
			t.configureApp = this._def.configureApp, e(this._def = t, !0);
		}), this._pendingResolve;
		e(this._def);
	}
	_mount(e) {
		this._app = this._createApp(e), this._inheritParentContext(), e.configureApp && e.configureApp(this._app), this._app._ceVNode = this._createVNode(), this._app.mount(this._root);
		let t = this._instance && this._instance.exposed;
		if (t) for (let e in t) J(this, e) || Object.defineProperty(this, e, { get: () => v(t[e]) });
	}
	_resolveProps(e) {
		let { props: t } = e, n = g(t) ? t : Object.keys(t || {});
		for (let e of Object.keys(this)) e[0] !== "_" && n.includes(e) && this._setProp(e, this[e]);
		for (let e of n.map(s)) Object.defineProperty(this, e, {
			get() {
				return this._getProp(e);
			},
			set(t) {
				this._setProp(e, t, !0, !this._patching);
			}
		});
	}
	_setAttr(e) {
		if (e.startsWith("data-v-")) return;
		let t = this.hasAttribute(e), n = t ? this.getAttribute(e) : rr, r = s(e);
		t && this._numberProps && this._numberProps[r] && (n = nt(n)), this._setProp(r, n, !1, !0);
	}
	_getProp(e) {
		return this._props[e];
	}
	_setProp(e, t, n = !0, r = !1) {
		if (t !== this._props[e] && (this._dirty = !0, t === rr ? delete this._props[e] : (this._props[e] = t, e === "key" && this._app && (this._app._ceVNode.key = t)), r && this._instance && this._update(), n)) {
			let n = this._ob;
			n && (this._processMutations(n.takeRecords()), n.disconnect()), t === !0 ? this.setAttribute(P(e), "") : typeof t == "string" || typeof t == "number" ? this.setAttribute(P(e), t + "") : t || this.removeAttribute(P(e)), n && n.observe(this, { attributes: !0 });
		}
	}
	_update() {
		let e = this._createVNode();
		this._app && (e.appContext = this._app._context), li(e, this._root);
	}
	_createVNode() {
		let e = {};
		this.shadowRoot || (e.onVnodeMounted = e.onVnodeUpdated = this._renderSlots.bind(this));
		let t = _(this._def, st(e, this._props));
		return this._instance || (t.ce = (e) => {
			this._instance = e, e.ce = this, e.isCE = !0;
			let t = (e, t) => {
				this.dispatchEvent(new CustomEvent(e, it(t[0]) ? st({ detail: t }, t[0]) : { detail: t }));
			};
			e.emit = (e, ...n) => {
				t(e, n), P(e) !== e && t(P(e), n);
			}, this._setParent();
		}), t;
	}
	_applyStyles(e, t, n) {
		if (!e) return;
		if (t) {
			if (t === this._def || this._styleChildren.has(t)) return;
			this._styleChildren.add(t);
		}
		let r = this._nonce, i = this.shadowRoot, a = n ? this._getStyleAnchor(n) || this._getStyleAnchor(this._def) : this._getRootStyleInsertionAnchor(i), o = null;
		for (let s = e.length - 1; s >= 0; s--) {
			let c = document.createElement("style");
			r && c.setAttribute("nonce", r), c.textContent = e[s], i.insertBefore(c, o || a), o = c, s === 0 && (n || this._styleAnchors.set(this._def, c), t && this._styleAnchors.set(t, c));
		}
	}
	_getStyleAnchor(e) {
		if (!e) return null;
		let t = this._styleAnchors.get(e);
		return t && t.parentNode === this.shadowRoot ? t : (t && this._styleAnchors.delete(e), null);
	}
	_getRootStyleInsertionAnchor(e) {
		for (let t = 0; t < e.childNodes.length; t++) {
			let n = e.childNodes[t];
			if (!(n instanceof HTMLStyleElement)) return n;
		}
		return null;
	}
	_parseSlots() {
		let e = this._slots = {}, t;
		for (; t = this.firstChild;) {
			let n = t.nodeType === 1 && t.getAttribute("slot") || "default";
			(e[n] || (e[n] = [])).push(t), this.removeChild(t);
		}
	}
	_renderSlots() {
		let e = this._getSlots(), t = this._instance.type.__scopeId;
		for (let n = 0; n < e.length; n++) {
			let r = e[n], i = r.getAttribute("name") || "default", a = this._slots[i], o = r.parentNode;
			if (a) for (let e of a) {
				if (t && e.nodeType === 1) {
					let n = t + "-s", r = document.createTreeWalker(e, 1), i;
					for (e.setAttribute(n, ""); i = r.nextNode();) i.setAttribute(n, "");
				}
				o.insertBefore(e, r);
			}
			else for (; r.firstChild;) o.insertBefore(r.firstChild, r);
			o.removeChild(r);
		}
	}
	_getSlots() {
		let e = [this];
		this._teleportTargets && e.push(...this._teleportTargets);
		let t = /* @__PURE__ */ new Set();
		for (let n of e) {
			let e = n.querySelectorAll("slot");
			for (let n = 0; n < e.length; n++) t.add(e[n]);
		}
		return Array.from(t);
	}
	_injectChildStyle(e, t) {
		this._applyStyles(e.styles, e, t);
	}
	_beginPatch() {
		this._patching = !0, this._dirty = !1;
	}
	_endPatch() {
		this._patching = !1, this._dirty && this._instance && this._update();
	}
	_hasShadowRoot() {
		return this._def.shadowRoot !== !1;
	}
	_removeChildStyle(e) {}
}, U = (e) => {
	let t = e.props["onUpdate:modelValue"] || !1;
	return g(t) ? (e) => oe(t, e) : t;
};
function W(e) {
	e.target.composing = !0;
}
function or(e) {
	let t = e.target;
	t.composing && (t.composing = !1, t.dispatchEvent(new Event("input")));
}
var G = /* @__PURE__ */ Symbol("_assign"), sr = /* @__PURE__ */ Symbol("_initialValue");
function cr(e, t, n) {
	return t && (e = e.trim()), n && (e = et(e)), e;
}
var lr = {
	created(e, { modifiers: { lazy: t, trim: n, number: r } }, i) {
		e.parentNode && (e.type === "text" ? e[sr] = e.defaultValue.replace(/[\r\n]/g, "") : e.type === "textarea" && (e[sr] = e.defaultValue.replace(/\r\n?/g, "\n"))), e[G] = U(i);
		let a = r || i.props && i.props.type === "number";
		V(e, t ? "change" : "input", (t) => {
			t.target.composing || e[G](cr(e.value, n, a));
		}), (n || a) && V(e, "change", () => {
			e.value = cr(e.value, n, a);
		}), t || (V(e, "compositionstart", W), V(e, "compositionend", or), V(e, "change", or));
	},
	mounted(e, { value: t, modifiers: { trim: n, number: r } }) {
		let i = t ?? "", a = e[sr];
		delete e[sr], a !== void 0 && (e.type === "text" || e.type === "textarea") && e.value !== a ? e[G](cr(e.value, n, r)) : e.value = i;
	},
	beforeUpdate(e, { value: t, oldValue: n, modifiers: { lazy: r, trim: i, number: a } }, o) {
		if (e[G] = U(o), e.composing) return;
		let s = (a || e.type === "number") && !/^0\d/.test(e.value) ? et(e.value) : e.value, c = t ?? "";
		if (s === c) return;
		let l = e.getRootNode();
		(l instanceof Document || l instanceof ShadowRoot) && l.activeElement === e && e.type !== "range" && (r && t === n || i && e.value.trim() === c) || (e.value = c);
	}
}, ur = {
	deep: !0,
	created(e, t, n) {
		e[G] = U(n), V(e, "change", () => {
			let t = e._modelValue, n = hr(e), r = e.checked, i = e[G];
			if (g(t)) {
				let e = ue(t, n), a = e !== -1;
				if (r && !a) i(t.concat(n));
				else if (!r && a) {
					let n = [...t];
					n.splice(e, 1), i(n);
				}
			} else if (ct(t)) {
				let e = new Set(t);
				r ? e.add(n) : e.delete(n), i(e);
			} else i(gr(e, r));
		});
	},
	mounted: dr,
	beforeUpdate(e, t, n) {
		e[G] = U(n), dr(e, t, n);
	}
};
function dr(e, { value: t, oldValue: n }, r) {
	e._modelValue = t;
	let i;
	if (g(t)) i = ue(t, r.props.value) > -1;
	else if (ct(t)) i = t.has(r.props.value);
	else {
		if (t === n) return;
		i = ut(t, gr(e, !0));
	}
	e.checked !== i && (e.checked = i);
}
var fr = {
	created(e, { value: t }, n) {
		e.checked = ut(t, n.props.value), e[G] = U(n), V(e, "change", () => {
			e[G](hr(e));
		});
	},
	beforeUpdate(e, { value: t, oldValue: n }, r) {
		e[G] = U(r), t !== n && (e.checked = ut(t, r.props.value));
	}
}, pr = {
	deep: !0,
	created(e, { value: t, modifiers: { number: n } }, r) {
		e._modelValue = t, V(e, "change", () => {
			let t = Array.prototype.filter.call(e.options, (e) => e.selected).map((e) => n ? et(hr(e)) : hr(e)), r = e.multiple, i = r ? ct(e._modelValue) ? new Set(t) : t : t[0], a = e._pendingValue = [r, r ? g(i) ? t.slice() : t : i];
			try {
				e[G](i);
			} finally {
				N(() => {
					e._pendingValue === a && (e._pendingValue = void 0);
				});
			}
		}), e[G] = U(r);
	},
	mounted(e, { value: t, modifiers: { number: n } }) {
		mr(e, t, n);
	},
	beforeUpdate(e, { value: t }, n) {
		e._modelValue = t, e[G] = U(n);
	},
	updated(e, { value: t, modifiers: { number: n } }) {
		let r = e._pendingValue;
		e._pendingValue = void 0, r && r[0] === e.multiple && function(e, t, n) {
			if (!n || g(e)) return ut(e, t);
			if (ct(e)) {
				if (e.size !== t.length) return !1;
				for (let n of t) if (!e.has(n)) return !1;
				return !0;
			}
			return !1;
		}(t, r[1], r[0]) || mr(e, t, n);
	}
};
function mr(e, t, n = !1) {
	let r = e.multiple, i = g(t);
	if (!r || i || ct(t)) {
		for (let a = 0, o = e.options.length; a < o; a++) {
			let o = e.options[a], s = hr(o);
			if (r) {
				if (i) {
					let e = typeof s;
					o.selected = e === "string" || e === "number" ? t.some((e) => String(e) === String(s)) : ue(t, s) > -1;
				} else o.selected = t.has(s) || n && typeof s == "string" && t.has(et(s));
			} else if (ut(hr(o), t)) {
				e.selectedIndex !== a && (e.selectedIndex = a);
				return;
			}
		}
		!r && e.selectedIndex !== -1 && (e.selectedIndex = -1);
	}
}
function hr(e) {
	return "_value" in e ? e._value : e.value;
}
function gr(e, t) {
	let n = t ? "_trueValue" : "_falseValue";
	return n in e ? e[n] : t;
}
var _r = {
	created(e, t, n) {
		ei(e, t, n, null, "created");
	},
	mounted(e, t, n) {
		ei(e, t, n, null, "mounted");
	},
	beforeUpdate(e, t, n, r) {
		ei(e, t, n, r, "beforeUpdate");
	},
	updated(e, t, n, r) {
		ei(e, t, n, r, "updated");
	}
};
function ei(e, t, n, r, i) {
	let a = function(e, t) {
		switch (e) {
			case "SELECT": return pr;
			case "TEXTAREA": return lr;
			default: switch (t) {
				case "checkbox": return ur;
				case "radio": return fr;
				default: return lr;
			}
		}
	}(e.tagName, n.props && n.props.type)[i];
	a && a(e, t, n, r);
}
var ti = [
	"ctrl",
	"shift",
	"alt",
	"meta"
], ni = {
	stop: (e) => e.stopPropagation(),
	prevent: (e) => e.preventDefault(),
	self: (e) => e.target !== e.currentTarget,
	ctrl: (e) => !e.ctrlKey,
	shift: (e) => !e.shiftKey,
	alt: (e) => !e.altKey,
	meta: (e) => !e.metaKey,
	left: (e) => "button" in e && e.button !== 0,
	middle: (e) => "button" in e && e.button !== 1,
	right: (e) => "button" in e && e.button !== 2,
	exact: (e, t) => ti.some((n) => e[`${n}Key`] && !t.includes(n))
}, ri = (e, t) => {
	if (!e) return e;
	let n = e._withMods ||= {}, r = t.join(".");
	return n[r] || (n[r] = ((n, ...r) => {
		for (let e = 0; e < t.length; e++) {
			let r = ni[t[e]];
			if (r && r(n, t)) return;
		}
		return e(n, ...r);
	}));
}, ii = {
	esc: "escape",
	space: " ",
	up: "arrow-up",
	left: "arrow-left",
	right: "arrow-right",
	down: "arrow-down",
	delete: "backspace"
}, ai = (e, t) => {
	let n = e._withKeys ||= {}, r = t.join(".");
	return n[r] || (n[r] = ((n) => {
		if (!("key" in n)) return;
		let r = P(n.key);
		if (t.some((e) => e === r || ii[e] === r)) return e(n);
	}));
}, oi = /* @__PURE__ */ st({ patchProp: t }, e), si;
function ci() {
	return si ||= tt(oi);
}
var li = ((...e) => {
	ci().render(...e);
}), ui = ((...e) => {
	let t = ci().createApp(...e), { mount: n } = t;
	return t.mount = (e) => {
		let r = se(e) ? document.querySelector(e) : e;
		if (!r) return;
		let i = t._component;
		R(i) || i.render || i.template || (i.template = r.innerHTML), r.nodeType === 1 && (r.textContent = "");
		let a = n(r, !1, function(e) {
			if (e instanceof SVGElement) return "svg";
			if (typeof MathMLElement == "function" && e instanceof MathMLElement) return "mathml";
		}(r));
		return r instanceof Element && (r.removeAttribute("v-cloak"), r.setAttribute("data-v-app", "")), a;
	}, t;
});
// node_modules/reka-ui/dist/shared/disabledAttr.js
function di(e) {
	return typeof e == "string" && !e.includes("-");
}
function fi(e, t, n) {
	return !n && t !== "template" && di(t) ? e || void 0 : e;
}
var pi = [
	"button",
	"input",
	"select",
	"textarea",
	"fieldset",
	"option",
	"optgroup"
];
function mi(e, t) {
	let n = t.disabled;
	return n != null && n !== !1 && t["aria-disabled"] === void 0 && t.ariaDisabled === void 0 && di(e) && e !== "template" && !pi.includes(e) ? "true" : void 0;
}
// node_modules/reka-ui/node_modules/@vueuse/shared/dist/index.js
var K = typeof window < "u" && typeof document < "u";
typeof WorkerGlobalScope < "u" && globalThis instanceof WorkerGlobalScope;
var q = (e) => e !== void 0;
K && window.document, K && window.navigator, K && window.location;
function hi(e) {
	let t = c(e);
	return t?.$el ?? t;
}
function gi(e, t, n, r = {}) {
	var i, a;
	let { clone: o = !1, passive: s = !1, eventName: c, deep: l = !1, defaultValue: J, shouldEmit: d } = r, f = ce(), M = n || f?.emit || (f == null || (i = f.$emit) == null ? void 0 : i.bind(f)) || (f == null || (a = f.proxy) == null || (a = a.$emit) == null ? void 0 : a.bind(f?.proxy)), m = c;
	t ||= "modelValue", m ||= `update:${t.toString()}`;
	let h = (e) => o ? typeof o == "function" ? o(e) : function(e) {
		return JSON.parse(JSON.stringify(e));
	}(e) : e, g = () => q(e[t]) ? h(e[t]) : J, te = (e) => {
		d ? d(e) && M(m, e) : M(m, e);
	};
	if (s) {
		let n = b(g()), r = !1;
		return ee(() => e[t], (e) => {
			r || (r = !0, n.value = h(e), N(() => r = !1));
		}), ee(n, (n) => {
			!r && (n !== e[t] || l) && te(n);
		}, { deep: l }), n;
	}
	return E({
		get() {
			return g();
		},
		set(e) {
			te(e);
		}
	});
}
// node_modules/reka-ui/dist/shared/renderSlotFragments.js
function _i(e) {
	return e ? e.flatMap((e) => e.type === D ? _i(e.children) : [e]) : [];
}
// node_modules/reka-ui/dist/shared/resolveElement.js
function ea(e) {
	if (e && "$el" in e && ["#text", "#comment"].includes(e.$el?.nodeName)) {
		let t = e.$.subTree;
		for (; t.component;) t = t.component.subTree;
		let n = e.$el.nextElementSibling;
		return t.anchor && n && n.compareDocumentPosition(t.anchor) & 4 ? n : void 0;
	}
	return hi(e);
}
// node_modules/reka-ui/dist/shared/useForwardExpose.js
function ta() {
	let e = ce(), t = b(), n = E(() => r());
	i(() => {
		n.value !== r() && re(t);
	});
	function r() {
		return ea(t.value);
	}
	if (!K) return {
		forwardRef: (e) => {
			t.value = e;
		},
		currentRef: t,
		currentElement: n
	};
	let a = Object.assign({}, e.exposed), o = {};
	for (let t in e.props) Object.defineProperty(o, t, {
		enumerable: !0,
		configurable: !0,
		get: () => e.props[t]
	});
	if (Object.keys(a).length > 0) for (let e in a) Object.defineProperty(o, e, {
		enumerable: !0,
		configurable: !0,
		get: () => a[e]
	});
	Object.defineProperty(o, "$el", {
		enumerable: !0,
		configurable: !0,
		get: () => {
			let n = t.value;
			return n ? n instanceof Element ? n : n.$el : e.vnode.el;
		}
	}), e.exposed = o;
	let s, c, l = [];
	return {
		forwardRef: function(r) {
			if (!(r && r === s && r === t.value && r.$.exposed === c && r.$el && function(e) {
				let t = 0;
				for (let n in e) if (l[t++] !== n) return !1;
				return t === l.length;
			}(c))) {
				if (t.value = r && "$el" in r && !r.$el ? null : r, s = void 0, c = void 0, l = [], !r || !t.value) e.exposed = o, n.value;
				else if (!(r instanceof Element) && !Object.hasOwn(r, "$el")) {
					let n = r.$.exposed, i = o;
					for (let e in n) {
						l.push(e), i === o && (i = Object.defineProperties({}, Object.getOwnPropertyDescriptors(o)));
						let n = Object.getOwnPropertyDescriptor(o, e);
						Object.defineProperty(i, e, {
							enumerable: !0,
							configurable: !0,
							get: () => {
								let r = t.value, i = r instanceof Element ? void 0 : r?.$?.exposed;
								return i && e in i ? i[e] : n?.get?.();
							}
						});
					}
					e.exposed = i, s = r, c = n;
				}
			}
		},
		currentRef: t,
		currentElement: n
	};
}
// node_modules/reka-ui/dist/shared/useAgentRegistration.js
var n = Symbol.for("reka-ui:agent"), ra = globalThis[n] ||= {}, 
// node_modules/reka-ui/dist/Primitive/Primitive.js
ia = [
	"area",
	"img",
	"input"
];
function aa(e) {
	return !!e && typeof e == "object" && (!!e.template || aa(e.extends) || Array.isArray(e.mixins) && e.mixins.some(aa));
}
var oa = /^[a-z][\w.-]*$/i, sa = /^(?:script|iframe|frame|frameset|object|embed|applet|base|link|meta|noscript)$/i, ca = /[_.]/, la = /*#__PURE__*/ y({
	name: "Primitive",
	inheritAttrs: !1,
	props: {
		asChild: {
			type: Boolean,
			default: !1
		},
		as: {
			type: [String, Object],
			default: "div"
		}
	},
	setup(e) {
		let { attrs: t, slots: n } = ce(), r = z(e), i = r.asChild ? "template" : r.as;
		return typeof i == "string" && ia.includes(i) ? () => pt(i, t) : i === "template" ? () => (
		// node_modules/reka-ui/dist/Primitive/Slot.js
		function(e, t) {
			if (!t.default) return null;
			let n = _i(t.default()), r = n.findIndex((e) => e.type !== x);
			if (r === -1) return n;
			let i = n[r], a = i.props ? u(e, i.props) : e;
			a !== e && delete a.ref;
			let o = le({
				...i,
				props: {}
			}, a);
			o.props.disabled === !1 && di(o.type) && (o.props.disabled = void 0);
			let s = mi(o.type, o.props);
			return s && (o.props["aria-disabled"] = s), n.length === 1 ? o : (n[r] = o, n);
		})(t, n) : () => {
			var e, i, a;
			let o = (typeof (e = r.as) == "string" ? (i = e, !oa.test(i) || sa.test(i) || !i.includes("-") && ca.test(i)) : (a = e) && typeof a == "object" && typeof a.render != "function" && typeof a.ssrRender != "function" && typeof a.setup != "function" && ((a.__v_isVNode || a.__isTeleport || a.__isSuspense || a.__isKeepAlive || Object.hasOwn(a, "__v_raw")) && !Object.values(a).some((e) => typeof e == "function") || aa(a))) ? "div" : r.as, s = mi(o, t);
			return pt(o, s ? {
				...t,
				"aria-disabled": s
			} : t, { default: n.default });
		};
	}
}), 
// node_modules/reka-ui/dist/VisuallyHidden/VisuallyHidden.js
ua = /* @__PURE__ */ y({
	__name: "VisuallyHidden",
	props: {
		feature: {
			type: String,
			required: !1,
			default: "focusable"
		},
		asChild: {
			type: Boolean,
			required: !1
		},
		as: {
			type: [
				String,
				Object,
				Function
			],
			required: !1,
			default: "span"
		}
	},
	setup(e) {
		let t = e;
		return (n, r) => (m(), S(v(la), {
			as: e.as,
			"as-child": e.asChild,
			"aria-label": function(e) {
				let { name: n } = e;
				return (t.feature === "fully-hidden" || String(e["aria-hidden"]) === "true") && typeof n == "string" && n ? n : void 0;
			}(n.$attrs),
			"aria-hidden": e.feature === "fully-hidden" ? "true" : void 0,
			"data-hidden": e.feature === "fully-hidden" ? "" : void 0,
			tabindex: e.feature === "fully-hidden" ? "-1" : void 0,
			style: {
				position: "absolute",
				border: 0,
				width: "1px",
				height: "1px",
				padding: 0,
				margin: "-1px",
				overflow: "hidden",
				clip: "rect(0, 0, 0, 0)",
				clipPath: "inset(50%)",
				whiteSpace: "nowrap",
				wordWrap: "normal",
				top: "-1px",
				left: "-1px"
			}
		}, {
			default: h(() => [ge(n.$slots, "default")]),
			_: 3
		}, 8, [
			"as",
			"as-child",
			"aria-label",
			"aria-hidden",
			"data-hidden",
			"tabindex"
		]));
	}
}), 
// node_modules/reka-ui/dist/VisuallyHidden/VisuallyHiddenInputBubble.js
da = /* @__PURE__ */ y({
	inheritAttrs: !1,
	__name: "VisuallyHiddenInputBubble",
	props: {
		name: {
			type: String,
			required: !0
		},
		value: {
			type: null,
			required: !0
		},
		checked: {
			type: Boolean,
			required: !1,
			default: void 0
		},
		required: {
			type: Boolean,
			required: !1
		},
		disabled: {
			type: Boolean,
			required: !1
		},
		feature: {
			type: String,
			required: !1,
			default: "fully-hidden"
		}
	},
	setup(e) {
		let t = e, { primitiveElement: n, currentElement: r } = (
		// node_modules/reka-ui/dist/Primitive/usePrimitiveElement.js
		function() {
			let e = b();
			return {
				primitiveElement: e,
				currentElement: E(() => ea(e.value))
			};
		})(), i = E(() => t.checked ?? t.value);
		return ee(i, (e, n) => {
			if (!r.value) return;
			let i = r.value, a = window.HTMLInputElement.prototype, o = t.checked === void 0 ? "value" : "checked", s = Object.getOwnPropertyDescriptor(a, o).set;
			if (s && e !== n) {
				let t = new Event("input", { bubbles: !0 }), n = new Event("change", { bubbles: !0 });
				s.call(i, e ?? ""), i.dispatchEvent(t), i.dispatchEvent(n);
			}
		}, { flush: "post" }), (e, r) => (m(), S(ua, u({
			ref_key: "primitiveElement",
			ref: n
		}, {
			...t,
			...e.$attrs
		}, { as: "input" }), null, 16));
	}
}), 
// node_modules/reka-ui/dist/VisuallyHidden/VisuallyHiddenInput.js
fa = /* @__PURE__ */ y({
	inheritAttrs: !1,
	__name: "VisuallyHiddenInput",
	props: {
		name: {
			type: String,
			required: !0
		},
		value: {
			type: null,
			required: !0
		},
		checked: {
			type: Boolean,
			required: !1,
			default: void 0
		},
		required: {
			type: Boolean,
			required: !1
		},
		disabled: {
			type: Boolean,
			required: !1
		},
		feature: {
			type: String,
			required: !1,
			default: "fully-hidden"
		}
	},
	setup(e) {
		let t = e, n = E(() => typeof t.value == "object" && Array.isArray(t.value) && t.value.length === 0 && t.required), r = E(() => typeof t.value == "string" || typeof t.value == "number" || typeof t.value == "boolean" || t.value === null || t.value === void 0 ? [{
			name: t.name,
			value: t.value
		}] : typeof t.value == "object" && Array.isArray(t.value) ? t.value.flatMap((e, n) => typeof e == "object" && e ? Object.entries(e).map(([e, r]) => ({
			name: `${t.name}[${n}][${e}]`,
			value: r
		})) : {
			name: `${t.name}[${n}]`,
			value: e
		}) : t.value !== null && typeof t.value == "object" && !Array.isArray(t.value) ? Object.entries(t.value).map(([e, n]) => ({
			name: `${t.name}[${e}]`,
			value: n
		})) : []);
		return (i, a) => (m(), p(D, null, [C(" We render single input if it's required "), n.value ? (m(), S(da, u({ key: e.name }, {
			...t,
			...i.$attrs
		}, {
			name: e.name,
			value: e.value
		}), null, 16, ["name", "value"])) : (m(!0), p(D, { key: 1 }, A(r.value, (e) => (m(), S(da, u({ key: e.name }, { ref_for: !0 }, {
			...t,
			...i.$attrs
		}, {
			name: e.name,
			value: e.value
		}), null, 16, ["name", "value"]))), 128))], 2112));
	}
}), 
// node_modules/reka-ui/dist/Switch/SwitchRoot.js
[pa, ma] = /*#__PURE__*/ function(e, t, n) {
	return function(e, t) {
		return [(n) => {
			let r = te(t, n);
			if (r || r === null) return r;
			throw Error(`Injection \`${t.toString()}\` not found. Component must be used within ${Array.isArray(e) ? `one of the following components: ${e.join(", ")}` : `\`${e}\``}`);
		}, (e) => (_e(t, e), e)];
	}(t, Symbol.for(`reka-ui@${e}:${t}Context`));
}("2.12.0", "SwitchRoot", void 0), ha = /* @__PURE__ */ y({
	inheritAttrs: !1,
	__name: "SwitchRoot",
	props: {
		defaultValue: {
			type: null,
			required: !1
		},
		modelValue: {
			type: null,
			required: !1,
			default: void 0
		},
		disabled: {
			type: Boolean,
			required: !1
		},
		id: {
			type: String,
			required: !1
		},
		value: {
			type: String,
			required: !1,
			default: "on"
		},
		trueValue: {
			type: null,
			required: !1,
			default: () => !0
		},
		falseValue: {
			type: null,
			required: !1,
			default: () => !1
		},
		asChild: {
			type: Boolean,
			required: !1
		},
		as: {
			type: [
				String,
				Object,
				Function
			],
			required: !1,
			default: "button"
		},
		name: {
			type: String,
			required: !1
		},
		required: {
			type: Boolean,
			required: !1
		}
	},
	emits: ["update:modelValue"],
	setup(e, { emit: t }) {
		let n = e, { disabled: r } = ie(n), i = gi(n, "modelValue", t, {
			defaultValue: n.defaultValue ?? n.falseValue,
			passive: n.modelValue === void 0
		}), a = E(() => i.value === n.trueValue);
		function o() {
			r.value || (i.value = a.value ? n.falseValue : n.trueValue);
		}
		let { forwardRef: s, currentElement: l } = ta(), J = (
		// node_modules/reka-ui/dist/shared/useFormControl.js
		function(e) {
			return E(() => !c(e) || !!hi(e)?.closest("form"));
		})(l), d = (
		// node_modules/reka-ui/dist/shared/useForwardScopeId.js
		function() {
			let e = ce()?.vnode?.scopeId;
			return e ? { [e]: "" } : {};
		})(), f = E(() => n.id && l.value ? document.querySelector(`[for="${n.id}"]`)?.innerText : void 0);
		return function(e, t, n, r, i) {
			ra.root?.(e, t, n, r, i);
		}("switch", ma({
			checked: a,
			toggleCheck: o,
			disabled: r
		}), n, l), (t, c) => (m(), p(D, null, [_(v(la), u({
			id: e.id,
			ref: v(s),
			role: "switch",
			type: e.as === "button" ? "button" : void 0,
			value: e.value,
			"aria-label": t.$attrs["aria-label"] || f.value,
			"aria-checked": a.value,
			"aria-required": e.required,
			"data-state": a.value ? "checked" : "unchecked",
			"data-disabled": v(r) ? "" : void 0,
			"as-child": e.asChild,
			as: e.as,
			disabled: v(fi)(v(r), n.as, n.asChild)
		}, {
			...v(d),
			...t.$attrs
		}, {
			onClick: o,
			onKeydown: ai(ri(o, ["prevent"]), ["enter"])
		}), {
			default: h(() => [ge(t.$slots, "default", {
				modelValue: v(i),
				checked: a.value
			})]),
			_: 3
		}, 16, [
			"id",
			"type",
			"value",
			"aria-label",
			"aria-checked",
			"aria-required",
			"data-state",
			"data-disabled",
			"as-child",
			"as",
			"disabled",
			"onKeydown"
		]), v(J) && e.name ? (m(), S(v(fa), u({
			key: 0,
			type: "checkbox",
			name: e.name,
			disabled: v(r),
			required: e.required,
			value: e.value,
			checked: a.value
		}, v(d)), null, 16, [
			"name",
			"disabled",
			"required",
			"value",
			"checked"
		])) : C("v-if", !0)], 64));
	}
}), 
// node_modules/reka-ui/dist/Switch/SwitchThumb.js
ga = /* @__PURE__ */ y({
	__name: "SwitchThumb",
	props: {
		asChild: {
			type: Boolean,
			required: !1
		},
		as: {
			type: [
				String,
				Object,
				Function
			],
			required: !1,
			default: "span"
		}
	},
	setup(e) {
		let t = pa();
		return ta(), (n, r) => (m(), S(v(la), {
			"data-state": v(t).checked.value ? "checked" : "unchecked",
			"data-disabled": v(t).disabled.value ? "" : void 0,
			"as-child": e.asChild,
			as: e.as
		}, {
			default: h(() => [ge(n.$slots, "default")]),
			_: 3
		}, 8, [
			"data-state",
			"data-disabled",
			"as-child",
			"as"
		]));
	}
}), 
// src/components/ui/Switch.vue
_a = /*@__PURE__*/ y({
	__name: "Switch",
	props: {
		defaultValue: { type: null },
		modelValue: { type: null },
		disabled: { type: Boolean },
		id: { type: String },
		value: { type: String },
		trueValue: { type: Boolean },
		falseValue: { type: Boolean },
		asChild: { type: Boolean },
		as: { type: [
			String,
			Object,
			Function
		] },
		name: { type: String },
		required: { type: Boolean },
		class: { type: String }
	},
	emits: ["update:modelValue"],
	setup(e, { emit: t }) {
		let n = e, r = (
		// node_modules/reka-ui/dist/shared/useForwardPropsEmits.js
		function(e, t) {
			let n = (
			// node_modules/reka-ui/dist/shared/useForwardProps.js
			function(e) {
				let t = ce(), n = Object.keys(t?.type.props ?? {}).reduce((e, n) => {
					let r = (t?.type.props[n]).default;
					return r !== void 0 && (e[n] = r), e;
				}, {}), r = na(e);
				return E(() => {
					let e = {}, i = t?.vnode.props ?? {};
					return Object.keys(i).forEach((t) => {
						e[s(t)] = i[t];
					}), Object.keys({
						...n,
						...e
					}).reduce((e, t) => (r.value[t] !== void 0 && (e[t] = r.value[t]), e), {});
				});
			})(e), r = t ? (
			// node_modules/reka-ui/dist/shared/useEmitAsProps.js
			function(e) {
				let t = ce(), n = t?.type.emits, r = {};
				return n?.length || console.warn(`No emitted event found. Please check component: ${t?.type.__name}`), n?.forEach((t) => {
					r[ot(s(t))] = (...n) => e(t, ...n);
				}), r;
			})(t) : {};
			return E(() => ({
				...n.value,
				...r
			}));
		})(E(() => {
			let { class: e, ...t } = n;
			return t;
		}), t);
		return (e, t) => (m(), S(v(ha), u(v(r), {
			as: "button",
			type: "button",
			class: v(me)("peer focus-visible:ring-ring focus-visible:ring-offset-background data-[state=checked]:bg-primary data-[state=unchecked]:bg-input inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border-2 border-transparent transition-colors focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:cursor-not-allowed disabled:opacity-50", n.class)
		}), {
			default: h(() => [_(v(ga), { class: "bg-background pointer-events-none block h-5 w-5 rounded-full shadow-lg ring-0 transition-transform data-[state=checked]:translate-x-5 data-[state=unchecked]:translate-x-0" })]),
			_: 1
		}, 16, ["class"]));
	}
}), 
// node_modules/@vueuse/shared/dist/index.js
r = typeof window < "u" && typeof document < "u";
typeof WorkerGlobalScope < "u" && globalThis instanceof WorkerGlobalScope;
var eo = (e) => e !== void 0;
r && window.document, r && window.navigator, r && window.location;
/* @__NO_SIDE_EFFECTS__ */
function Y(e, t, n, r = {}) {
	var i, a;
	let { clone: o = !1, passive: s = !1, eventName: c, deep: l = !1, defaultValue: J, shouldEmit: d } = r, f = ce(), M = n || f?.emit || (f == null || (i = f.$emit) == null ? void 0 : i.bind(f)) || (f == null || (a = f.proxy) == null || (a = a.$emit) == null ? void 0 : a.bind(f?.proxy)), m = c;
	t ||= "modelValue", m ||= `update:${t.toString()}`;
	let h = (e) => o ? typeof o == "function" ? o(e) : function(e) {
		return JSON.parse(JSON.stringify(e));
	}(e) : e, g = () => eo(e[t]) ? h(e[t]) : J, te = (e) => {
		d ? d(e) && M(m, e) : M(m, e);
	};
	if (s) {
		let n = g(), r = b(n), i = !1;
		return ee(() => e[t], (e) => {
			i || (i = !0, r.value = h(e), N(() => i = !1));
		}), ee(r, (n) => {
			!i && (n !== e[t] || l) && te(n);
		}, { deep: l }), r;
	}
	return E({
		get() {
			return g();
		},
		set(e) {
			te(e);
		}
	});
}
// src/components/ui/Input.vue?vue&type=script&setup=true&lang.ts
var X = ["type", "placeholder"], 
// src/components/ui/Input.vue
Z = /*@__PURE__*/ y({
	__name: "Input",
	props: {
		defaultValue: { type: [String, Number] },
		modelValue: { type: [String, Number] },
		type: { type: String },
		placeholder: { type: String },
		class: { type: String }
	},
	emits: ["update:modelValue"],
	setup(e, { emit: t }) {
		let n = e, r = /* @__PURE__ */ Y(n, "modelValue", t, {
			passive: !0,
			defaultValue: n.defaultValue
		});
		return (t, i) => o((m(), p("input", {
			"onUpdate:modelValue": i[0] ||= (e) => l(r) ? r.value = e : null,
			type: e.type ?? "text",
			placeholder: e.placeholder,
			class: O(v(me)("border-input bg-background ring-offset-background placeholder:text-muted-foreground focus-visible:ring-ring flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:cursor-not-allowed disabled:opacity-50", n.class))
		}, null, 10, X)), [[_r, v(r)]]);
	}
}), 
// src/components/ui/Select.vue?vue&type=script&setup=true&lang.ts
to = ["id", "disabled"], 
// src/components/ui/Select.vue
no = /*@__PURE__*/ y({
	__name: "Select",
	props: {
		modelValue: { type: String },
		class: { type: String },
		id: { type: String },
		disabled: { type: Boolean }
	},
	emits: ["update:modelValue"],
	setup(e, { emit: t }) {
		let n = e, r = /* @__PURE__ */ Y(n, "modelValue", t, { passive: !0 });
		return (t, i) => (m(), p("div", { class: O(v(me)("relative inline-block", n.class)) }, [o(j("select", {
			id: e.id,
			"onUpdate:modelValue": i[0] ||= (e) => l(r) ? r.value = e : null,
			disabled: e.disabled,
			class: "border-input bg-background ring-offset-background focus-visible:ring-ring h-10 w-full cursor-pointer appearance-none rounded-md border py-2 pr-8 pl-3 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:cursor-not-allowed disabled:opacity-50"
		}, [ge(t.$slots, "default")], 8, to), [[pr, v(r)]]), i[1] ||= j("svg", {
			class: "text-muted-foreground pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2",
			width: "10",
			height: "6",
			viewBox: "0 0 10 6",
			fill: "none",
			"aria-hidden": "true"
		}, [j("path", {
			d: "M1 1L5 5L9 1",
			stroke: "currentColor",
			"stroke-width": "1.5",
			"stroke-linecap": "round",
			"stroke-linejoin": "round"
		})], -1)], 2));
	}
}), 
// src/components/ui/Label.vue?vue&type=script&setup=true&lang.ts
ro = ["for"], 
// src/components/ui/Label.vue
Q = /*@__PURE__*/ y({
	__name: "Label",
	props: {
		for: { type: String },
		class: { type: String }
	},
	setup(e) {
		return (e, t) => (m(), p("label", {
			for: e.$props.for,
			class: O(["text-sm leading-none font-medium", e.$props.class])
		}, [ge(e.$slots, "default")], 10, ro));
	}
}), 
// src/components/ui/HelpText.vue?vue&type=script&setup=true&lang.ts
io = { class: "inline_help" }, 
// src/components/ui/HelpText.vue
$ = /*@__PURE__*/ y({
	__name: "HelpText",
	setup(e) {
		return (e, t) => (m(), p("blockquote", io, [ge(e.$slots, "default")]));
	}
}), 
// src/components/TabNavigation.vue?vue&type=script&setup=true&lang.ts
ao = {
	role: "tablist",
	"aria-label": "Incus settings sections",
	class: "mb-6 flex gap-1 border-b border-border"
}, oo = [
	"id",
	"aria-selected",
	"aria-controls",
	"tabindex",
	"onClick",
	"onKeydown"
], 
// src/components/TabNavigation.vue
so = /*@__PURE__*/ y({
	__name: "TabNavigation",
	props: {
		modelValue: { required: !0 },
		modelModifiers: {}
	},
	emits: ["update:modelValue"],
	setup(e) {
		let t = M(e, "modelValue"), n = [
			{
				id: "builder",
				label: "Builder"
			},
			{
				id: "jails",
				label: "Containers"
			},
			{
				id: "config",
				label: "Config"
			}
		];
		return (e, r) => (m(), p("div", ao, [(m(), p(D, null, A(n, (e) => j("button", {
			id: `incus-tab-${e.id}`,
			key: e.id,
			role: "tab",
			type: "button",
			"aria-selected": t.value === e.id,
			"aria-controls": `incus-panel-${e.id}`,
			tabindex: t.value === e.id ? 0 : -1,
			class: O(["-mb-px cursor-pointer border-b-[3px] px-4 py-2 text-xs font-semibold tracking-[0.08em] uppercase transition-colors", t.value === e.id ? "border-primary text-foreground" : "border-transparent text-muted-foreground hover:text-foreground"]),
			onClick: (n) => t.value = e.id,
			onKeydown: (r) => function(e, r) {
				let i = n.findIndex((e) => e.id === r), a = null;
				e.key === "ArrowRight" ? a = (i + 1) % n.length : e.key === "ArrowLeft" ? a = (i - 1 + n.length) % n.length : e.key === "Home" ? a = 0 : e.key === "End" && (a = n.length - 1), a !== null && (e.preventDefault(), t.value = n[a].id, document.getElementById(`incus-tab-${n[a].id}`)?.focus());
			}(r, e.id)
		}, w(e.label), 43, oo)), 64))]));
	}
}), 
// src/lib/polling.ts
co = 2e3;
function lo(e, t, n = {}) {
	let r = !1, i = null, a = null, o = new AbortController(), s = typeof document > "u" ? null : document, c = {
		signal: o.signal,
		isActive: () => !r && !o.signal.aborted
	}, l = () => {
		r || (a = setTimeout(() => void J(), t));
	}, J = async () => {
		if (!r) {
			if (s?.hidden) l();
			else return i ||= e(c).catch((e) => {
				c.isActive() && n.onError?.(e);
			}).finally(() => {
				i = null, l();
			});
		}
	};
	n.immediate ? J() : l();
	let d = () => {
		s?.hidden || r || i || (a && clearTimeout(a), a = null, J());
	};
	return s?.addEventListener("visibilitychange", d), {
		stop() {
			r = !0, o.abort(), a && clearTimeout(a), a = null, s?.removeEventListener("visibilitychange", d);
		},
		trigger: J
	};
}
// src/lib/configPayload.ts
function uo(e, t) {
	let { tsAuthKeyConfigured: n, ...r } = e, i = {
		...r,
		jailIpv6: "none"
	};
	return t.clear ? {
		...i,
		tsAuthKey: ""
	} : t.replacement ? {
		...i,
		tsAuthKey: t.replacement
	} : i;
}
// src/graphql/operations.ts
var fo = "query { incusConfig {\n  enabled stateDir storageDriver storageSource storagePoolName jailBridge jailSubnet jailNat jailIpv6\n  aclName aclBlock aclAllow aclDefaultEgress aclDefaultIngress jailProfile jailImage jailNesting jailCpu jailMemory\n  jailWorkspaceRoot jailAgentUid jailAgentGid jailBindMounts tsAuthKeyConfigured dashboardWidgetEnable\n} }", po = "query { incusHealthy incusPluginHealth { status message } jails { name status ipv4 cpuUsageNs memoryUsageBytes memoryTotalBytes } }", mo = "mutation($input: IncusConfigInput!) { updateIncusConfig(input: $input) { enabled } }", ho = "mutation($name: String!, $action: JailAction!) { setJailState(name: $name, action: $action) }", go = "mutation($name: String!) { deleteJail(name: $name) }", _o = "mutation($name: String!, $image: String, $allowSudo: Boolean) { launchJail(name: $name, image: $image, allowSudo: $allowSudo) }", es = "query($name: String!) { jailDetail(name: $name) { name profiles imageOs imageRelease imageDescription storagePool networkBridge cpuLimit cpuLimitIsOverride memoryLimit memoryLimitIsOverride workspaceHostPath workspaceIsOverride sudoEnabled } }", ts = "mutation($name: String!) { grantJailSudo(name: $name) }", ns = "mutation($name: String!, $command: String!) { startPrivilegedCommand(name: $name, command: $command) }", rs = "query($id: String!) { privilegedCommandStatus(id: $id) { id command status exitCode stdout stderr message } }", is = "mutation($name: String!, $hostPath: String!) { setJailWorkspace(name: $name, hostPath: $hostPath) }", as = "mutation($name: String!) { clearJailWorkspace(name: $name) }", os = "mutation($name: String!, $cpu: String, $memory: String) { setJailLimits(name: $name, cpu: $cpu, memory: $memory) }", ss = "mutation($distro: String!, $release: String!, $packages: [String!]!, $alias: String!, $basedOn: String, $postInstallCommands: [String!]) { buildJailImage(distro: $distro, release: $release, packages: $packages, alias: $alias, basedOn: $basedOn, postInstallCommands: $postInstallCommands) }", cs = "mutation($alias: String!) { deleteJailImage(alias: $alias) }", ls = "query($query: String!, $distro: String, $release: String) { searchAllPackages(query: $query, distro: $distro, release: $release) { results { ecosystem name description version } errors { ecosystem message } } }", us = "query($buildId: String!) { jailImageBuildStatus(buildId: $buildId) { id status alias distro release packages logTail error } }", ds = "query { builderPresets { name distro release packages } }", fs = "mutation($input: BuilderPresetInput!) { saveBuilderPreset(input: $input) { name } }", ps = "mutation($name: String!) { deleteBuilderPreset(name: $name) }", ms = "query { jailImages { alias distro release packages isMaster basedOn createdAt } }", hs = "mutation($alias: String!, $isMaster: Boolean!) { setMasterImage(alias: $alias, isMaster: $isMaster) { alias isMaster } }", gs = "mutation { pruneStaleImageRecords }", _s = "mutation($name: String!) { migrateJailWorkspace(name: $name) }", ec = "mutation($name: String!, $formula: String!) { installHomebrewFormula(name: $name, formula: $formula) }", tc = "query($id: String!) { homebrewInstallStatus(id: $id) { id formula status message } }", 
// src/App.vue?vue&type=script&setup=true&lang.ts
nc = { class: "unapi w-full max-w-4xl text-foreground xl:max-w-6xl 2xl:max-w-[1600px] min-[1920px]:max-w-[1880px] min-[2560px]:max-w-[2200px]" }, rc = {
	key: 0,
	class: "py-8 text-muted-foreground"
}, ic = {
	key: 0,
	role: "alert",
	class: "mb-4 rounded-md border border-destructive/50 bg-destructive/10 px-4 py-3 text-sm text-destructive"
}, ac = {
	key: 1,
	role: "alert",
	"data-testid": "incus-degraded",
	class: "mb-4 rounded-md border border-orange bg-orange/10 px-4 py-3 text-sm"
}, oc = { class: "mt-1" }, sc = { class: "mb-6 flex items-center gap-3 border-b border-border pb-4" }, cc = { class: "ml-auto flex items-center gap-3" }, lc = {
	key: 2,
	id: "incus-panel-builder",
	role: "tabpanel",
	"aria-labelledby": "incus-tab-builder",
	tabindex: "0"
}, uc = { class: "grid grid-cols-1 items-start gap-6 xl:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)]" }, dc = { class: "mb-6 rounded-lg border border-border bg-card p-4 xl:mb-0" }, fc = {
	key: 0,
	class: "mb-3 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, pc = {
	key: 1,
	class: "text-sm text-muted-foreground"
}, mc = {
	key: 2,
	class: "mb-3 flex flex-wrap gap-2"
}, hc = ["onClick"], gc = { class: "font-mono text-muted-foreground" }, _c = ["onClick"], el = { class: "flex gap-2" }, tl = { class: "mt-5 border-t border-border pt-4" }, nl = { class: "mb-2 flex items-center justify-between gap-3" }, rl = {
	key: 0,
	class: "mb-3 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, il = {
	key: 1,
	class: "mb-3 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs"
}, al = {
	key: 2,
	class: "text-sm text-muted-foreground"
}, ol = {
	key: 3,
	class: "flex flex-col gap-2"
}, sl = { class: "min-w-0 flex-1" }, cl = { class: "flex items-center gap-2" }, ll = { class: "font-mono text-[13px] font-medium" }, ul = { class: "text-xs text-muted-foreground" }, dl = { class: "mt-0.5 truncate text-xs text-muted-foreground" }, fl = { class: "mt-5 border-t border-border pt-4" }, pl = ["aria-expanded"], ml = {
	key: 0,
	id: "config-import-panel",
	class: "mt-3 flex flex-col gap-4"
}, hl = {
	key: 0,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, gl = {
	key: 1,
	class: "mt-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs"
}, _l = {
	key: 0,
	class: "text-foreground"
}, eu = {
	key: 1,
	class: "mt-1"
}, tu = { class: "font-mono" }, nu = {
	key: 2,
	class: "mt-1"
}, ru = {
	key: 3,
	class: "mt-1"
}, iu = { class: "ml-4 list-disc text-muted-foreground" }, au = { class: "border-t border-border pt-4" }, ou = { class: "flex gap-2" }, su = {
	key: 0,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, cu = {
	key: 1,
	class: "mt-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs"
}, lu = { class: "font-mono" }, uu = { class: "border-t border-border pt-4" }, du = { class: "flex flex-wrap gap-2" }, fu = { class: "mb-6 rounded-lg border border-border bg-card p-4" }, pu = {
	key: 0,
	class: "mb-4 rounded-md border border-destructive/50 bg-destructive/10 px-4 py-3 text-sm text-destructive"
}, mu = {
	key: 1,
	class: "mb-4 flex items-center gap-2 rounded-md border border-primary/40 bg-primary/10 px-3 py-2 text-xs"
}, hu = { class: "font-mono font-medium" }, gu = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, _u = { class: "flex justify-self-end gap-2" }, ed = ["value"], td = { class: "flex justify-self-end gap-2" }, nd = ["value"], rd = { class: "mt-5 border-t border-border pt-4" }, id = {
	key: 0,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, ad = {
	key: 1,
	class: "mt-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs text-muted-foreground"
}, od = {
	key: 2,
	class: "mt-2 text-xs text-muted-foreground"
}, sd = {
	key: 3,
	class: "mt-2 flex max-h-64 flex-col gap-1 overflow-y-auto"
}, cd = { class: "min-w-0 flex-1" }, ld = { class: "font-mono font-medium" }, ud = {
	key: 0,
	class: "ml-1.5 font-mono text-muted-foreground"
}, dd = {
	key: 1,
	class: "truncate text-muted-foreground"
}, fd = {
	key: 1,
	class: "shrink-0 text-muted-foreground"
}, pd = {
	key: 4,
	class: "mt-2 text-xs text-muted-foreground"
}, md = {
	key: 5,
	class: "mt-3"
}, hd = { class: "flex flex-wrap gap-1.5" }, gd = ["aria-label", "onClick"], _d = {
	key: 6,
	class: "mt-3"
}, ef = { class: "flex flex-col gap-1" }, tf = { class: "flex-1" }, nf = ["aria-label", "onClick"], rf = { class: "mt-4" }, af = { class: "mt-4 flex justify-end" }, of = { class: "rounded-lg border border-border bg-card p-4" }, sf = {
	key: 0,
	class: "flex items-center gap-2 rounded-md border border-neutral-800 bg-neutral-950 px-3 py-2.5"
}, cf = {
	key: 1,
	class: "flex flex-col gap-4"
}, lf = { class: "mb-2 flex items-center justify-between gap-3" }, uf = { class: "flex items-center gap-2" }, df = { class: "text-sm font-medium" }, ff = { class: "text-xs text-muted-foreground" }, pf = {
	key: 0,
	class: "mb-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, mf = { class: "flex items-center gap-2 rounded-t-md border border-b-0 border-neutral-800 bg-neutral-950 px-3 py-1.5" }, hf = { class: "font-mono text-[11px] text-neutral-400" }, gf = { class: "max-h-48 overflow-auto rounded-b-md border border-neutral-800 bg-neutral-950 p-2.5 text-xs font-mono whitespace-pre-wrap text-neutral-200" }, _f = {
	key: 3,
	id: "incus-panel-jails",
	role: "tabpanel",
	"aria-labelledby": "incus-tab-jails",
	tabindex: "0"
}, ep = { class: "mb-6 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6" }, tp = { class: "rounded-lg border border-border bg-card p-3" }, np = { class: "mt-1 font-mono text-xl" }, rp = { class: "rounded-lg border border-border bg-card p-3" }, ip = { class: "mt-1 font-mono text-xl" }, ap = { class: "rounded-lg border border-border bg-card p-3" }, op = { class: "mt-1 font-mono text-xl" }, sp = { class: "rounded-lg border border-border bg-card p-3" }, cp = { class: "mt-1.5" }, lp = { class: "rounded-lg border border-border bg-card p-3" }, up = { class: "mt-1 font-mono text-xl" }, dp = { class: "rounded-lg border border-border bg-card p-3" }, fp = { class: "mt-1 font-mono text-xl" }, pp = {
	key: 0,
	viewBox: "0 0 80 24",
	width: "80",
	height: "24",
	class: "mt-1 text-primary",
	preserveAspectRatio: "none"
}, mp = ["points"], hp = { class: "mb-6 grid grid-cols-1 items-start gap-4 xl:grid-cols-2" }, gp = { class: "rounded-lg border border-border bg-card p-4" }, _p = { class: "grid grid-cols-2 gap-3 sm:grid-cols-3 xl:grid-cols-2 2xl:grid-cols-3" }, em = { class: "mt-1 font-mono text-sm" }, tm = { class: "mt-1 font-mono text-sm" }, nm = { class: "mt-1 font-mono text-sm" }, rm = { class: "mt-1 font-mono text-sm" }, im = { class: "mt-1 font-mono text-sm" }, am = { class: "rounded-lg border border-border bg-card p-4" }, om = { class: "flex flex-col gap-3 sm:flex-row sm:items-end" }, sm = { class: "flex-1" }, cm = { class: "flex-1" }, lm = { value: "" }, um = ["value"], dm = {
	key: 0,
	class: "mt-2 text-xs text-destructive"
}, fm = { class: "mt-3 flex items-center gap-2.5" }, pm = { class: "rounded-lg border border-border bg-card p-4" }, mm = { class: "mb-4 flex items-center justify-between gap-3" }, hm = {
	key: 0,
	class: "text-sm text-muted-foreground"
}, gm = { class: "mb-3 text-xs text-muted-foreground" }, _m = { class: "grid grid-cols-1 gap-4 xl:grid-cols-2" }, eh = { class: "flex flex-wrap items-center justify-between gap-2" }, th = { class: "flex min-w-0 items-center gap-2" }, nh = { class: "truncate font-mono text-[13px] font-medium" }, rh = {
	key: 0,
	class: "shrink-0 inline-flex items-center rounded-full bg-unraid-green-200 px-1.5 py-0.5 text-[10px] font-semibold text-unraid-green-800",
	title: "This container's IPv4 falls within the configured subnet."
}, ih = { class: "shrink-0 font-mono text-xs text-muted-foreground" }, ah = { class: "mt-3 grid grid-cols-2 gap-3" }, oh = ["title"], sh = { class: "mt-1 flex items-center gap-2" }, ch = { class: "h-1.5 w-16 overflow-hidden rounded-full bg-muted" }, lh = { class: "font-mono text-[13px]" }, uh = {
	key: 0,
	viewBox: "0 0 80 24",
	width: "60",
	height: "18",
	class: "text-primary",
	preserveAspectRatio: "none"
}, dh = ["points"], fh = { class: "mt-1 flex items-center gap-2" }, ph = { class: "font-mono text-[13px]" }, mh = {
	key: 0,
	viewBox: "0 0 80 24",
	width: "60",
	height: "18",
	class: "text-primary",
	preserveAspectRatio: "none"
}, hh = ["points"], gh = {
	key: 0,
	class: "mt-1 h-1 w-20 overflow-hidden rounded-full bg-muted"
}, _h = { class: "mt-3 flex flex-wrap gap-2" }, eg = {
	key: 0,
	class: "mt-3 rounded-md border border-border bg-muted/30 p-3"
}, tg = {
	key: 0,
	class: "text-xs text-muted-foreground"
}, ng = { class: "grid grid-cols-2 gap-3 sm:grid-cols-4" }, rg = { class: "mt-1 font-mono text-xs" }, ig = { class: "mt-1 font-mono text-xs" }, ag = { class: "mt-1 font-mono text-xs" }, og = { class: "mt-1 font-mono text-xs" }, sg = { class: "mt-4 grid grid-cols-1 gap-3 border-t border-border pt-3 sm:grid-cols-2" }, cg = { class: "flex flex-wrap items-end gap-2" }, lg = { class: "flex gap-1.5" }, ug = { class: "flex gap-1.5" }, dg = { class: "flex gap-2" }, fg = {
	key: 0,
	class: "mt-3 flex flex-wrap items-center gap-3 rounded-md border border-orange-500/40 bg-orange-500/10 px-3 py-2 text-xs"
}, pg = {
	key: 1,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, mg = { class: "mt-4 border-t border-border pt-3" }, hg = { class: "mb-1 flex items-center gap-1.5 text-xs font-medium" }, gg = { class: "mt-4 border-t border-border pt-3" }, _g = { class: "flex flex-wrap gap-2" }, e_ = {
	key: 0,
	class: "mt-1.5 text-xs text-unraid-green-800"
}, t_ = {
	key: 1,
	class: "mt-1.5 text-xs text-destructive"
}, n_ = { class: "mt-4 border-t border-border pt-3" }, r_ = { class: "flex flex-wrap gap-2" }, i_ = {
	key: 0,
	class: "mt-2"
}, a_ = {
	key: 0,
	class: "mt-1 max-h-40 overflow-auto rounded-md border border-neutral-800 bg-neutral-950 p-2 text-[11px] whitespace-pre-wrap text-neutral-200"
}, o_ = {
	key: 4,
	id: "incus-panel-config",
	role: "tabpanel",
	"aria-labelledby": "incus-tab-config",
	tabindex: "0"
}, s_ = { class: "columns-1 gap-4 xl:columns-2" }, c_ = { class: "mb-4 break-inside-avoid rounded-lg border border-border bg-card p-4" }, l_ = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, u_ = { class: "mt-4 border-t border-border pt-4" }, d_ = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, f_ = { class: "mb-4 break-inside-avoid rounded-lg border border-border bg-card p-4" }, p_ = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, m_ = { class: "mt-4 border-t border-border pt-4" }, h_ = {
	key: 0,
	class: "mb-2 flex flex-wrap gap-1.5"
}, g_ = ["aria-label", "onClick"], __ = { class: "flex gap-2" }, e1 = {
	key: 1,
	class: "mt-1.5 text-xs text-destructive"
}, t1 = { class: "mt-4" }, n1 = {
	key: 0,
	class: "mb-2 flex flex-wrap gap-1.5"
}, r1 = ["aria-label", "onClick"], i1 = { class: "flex gap-2" }, a1 = {
	key: 1,
	class: "mt-1.5 text-xs text-destructive"
}, o1 = { class: "mt-4 border-t border-border pt-4" }, s1 = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, c1 = { class: "flex justify-self-end gap-2" }, l1 = { class: "mb-4 break-inside-avoid rounded-lg border border-border bg-card p-4" }, u1 = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, d1 = {
	key: 0,
	class: "col-span-2 -mt-2 text-xs text-destructive"
}, f1 = {
	key: 1,
	class: "col-span-2 -mt-2 text-xs text-destructive"
}, p1 = { class: "mt-4 border-t border-border pt-4" }, m1 = { class: "mb-8 flex justify-end" }, h1 = 5e3, g1 = "__other__", _1 = "__other__", e0 = 400, 
// src/main.ts
t0 = /* @__PURE__ */ function(e, t, n) {
	let r = y(e, t);
	it(r) && (r = st({}, r, t));
	class i extends ar {
		constructor(e) {
			super(r, e, n);
		}
	}
	return i.def = r, i;
}(/*@__PURE__*/ y({
	__name: "App",
	setup(e) {
		let t = ft(() => import("./incus-settings-Terminal-Bl-i_2Cf.js")), n = b("jails"), r = b(!0), i = b(!1), s = b(null), c = b(!1), J = b(null), d = E(() => c.value && J.value?.status === "degraded"), M = b([]), g = b(""), te = E(() => {
			var e = g.value;
			return e.trim() ? pr.test(e.trim()) ? "" : `"${e}" isn't a valid container name — letters, digits, and hyphens only, can't start or end with a hyphen.` : "";
		}), re = E(() => mr(x.jailCpu)), ie = E(() => hr(x.jailMemory)), ae = b(""), P = b(!1), oe = b(null), x = f({
			enabled: !1,
			stateDir: "",
			storageDriver: "dir",
			storageSource: "",
			storagePoolName: "",
			jailBridge: "",
			jailSubnet: "",
			jailNat: !0,
			jailIpv6: "none",
			aclName: "",
			aclBlock: "",
			aclAllow: "",
			aclDefaultEgress: "allow",
			aclDefaultIngress: "drop",
			jailProfile: "",
			jailImage: "",
			jailNesting: !1,
			jailCpu: "",
			jailMemory: "",
			jailWorkspaceRoot: "",
			jailAgentUid: "",
			jailAgentGid: "",
			jailBindMounts: "",
			tsAuthKeyConfigured: !1,
			dashboardWidgetEnable: !0
		}), { runningJails: se, stoppedJailsCount: ce, totalMemoryUsageBytes: le, totalCpuUsageNs: ue, fleetHistory: fe, formatDuration: me, formatBytes: he, formatMemory: ge, memoryFillPct: _e, updateCpuSamplesAndHistory: et, cpuRateLabel: tt, cpuRatePct: nt, cpuRateSuffix: it, jailCpuHistory: at, totalCpuRateLabel: ot, sparklinePoints: st } = (
		// src/composables/useResourceMetrics.ts
		function(e, t) {
			let n = f(/* @__PURE__ */ new Map()), r = f(/* @__PURE__ */ new Map()), i = b([]), a = f(/* @__PURE__ */ new Map()), o = E(() => e.value.filter((e) => e.status.toLowerCase() === "running"));
			function s(e) {
				if (e == null) return "—";
				if (e === 0) return "0 B";
				let t = [
					"B",
					"KiB",
					"MiB",
					"GiB",
					"TiB"
				], n = Math.min(Math.floor(Math.log(e) / Math.log(1024)), t.length - 1), r = e / 1024 ** n;
				return `${r >= 10 || n === 0 ? Math.round(r) : r.toFixed(1)} ${t[n]}`;
			}
			function c(e) {
				return !e.memoryTotalBytes || e.memoryUsageBytes == null ? null : Math.min(100, Math.round(Number(e.memoryUsageBytes) / Number(e.memoryTotalBytes) * 100));
			}
			function l() {
				let e = t().trim();
				if (!/^\d+$/.test(e)) return null;
				let n = Number(e);
				return n > 0 ? n : null;
			}
			return {
				runningJails: o,
				stoppedJailsCount: E(() => e.value.length - o.value.length),
				totalMemoryUsageBytes: E(() => o.value.reduce((e, t) => e + Number(t.memoryUsageBytes ?? 0), 0)),
				totalCpuUsageNs: E(() => o.value.reduce((e, t) => e + BigInt(t.cpuUsageNs ?? "0"), 0n)),
				fleetHistory: i,
				formatDuration: function(e) {
					if (e == null) return "—";
					let t = Math.floor(e / 1e9), n = Math.floor(t / 3600), r = Math.floor(t % 3600 / 60), i = t % 60;
					return n > 0 ? `${n}h ${r}m ${i}s` : r > 0 ? `${r}m ${i}s` : `${i}s`;
				},
				formatBytes: s,
				formatMemory: function(e) {
					if (e.memoryUsageBytes == null) return "—";
					let t = s(Number(e.memoryUsageBytes));
					return e.memoryTotalBytes ? `${t} / ${s(Number(e.memoryTotalBytes))}` : t;
				},
				memoryFillPct: c,
				updateCpuSamplesAndHistory: function() {
					let t = Date.now(), o = 0, s = !1, l = 0, J = 0;
					for (let i of e.value) {
						if (i.cpuUsageNs == null) {
							n.delete(i.name), a.delete(i.name);
							continue;
						}
						let e = BigInt(i.cpuUsageNs), d = n.get(i.name);
						if (d) {
							let n = e - d.cpuUsageNs, f = t - d.atMs;
							if (n >= 0n && f > 0) {
								let e = Number(n) / (f * 1e6) * 100;
								a.set(i.name, e);
								let d = c(i), M = r.get(i.name) ?? [];
								M.push({
									atMs: t,
									cpuPct: e,
									memPct: d
								}), M.length > 30 && M.shift(), r.set(i.name, M), i.status.toLowerCase() === "running" && (o += e, s = !0, d !== null && (l += d, J++));
							} else a.delete(i.name);
						} else a.delete(i.name);
						n.set(i.name, {
							atMs: t,
							cpuUsageNs: e
						});
					}
					let d = new Set(e.value.map((e) => e.name));
					for (let e of [
						n,
						r,
						a
					]) for (let t of Array.from(e.keys())) d.has(t) || e.delete(t);
					s && (i.value.push({
						atMs: t,
						cpuPct: o,
						memPct: J ? l / J : null
					}), i.value.length > 30 && i.value.shift());
				},
				cpuRateLabel: (e) => a.has(e.name) ? `${a.get(e.name).toFixed(+(a.get(e.name) < 10))}%` : "—",
				cpuRatePct: (e) => {
					let t = a.get(e.name);
					return t === void 0 ? null : Math.min(100, Math.max(0, Math.round(l() ? t / l() : t)));
				},
				cpuRateSuffix: () => l() ? `of ${l()} core${l() === 1 ? "" : "s"}` : "of 1 core",
				jailCpuHistory: (e) => r.get(e) ?? [],
				totalCpuRateLabel: () => i.value.length ? `${i.value.at(-1).cpuPct.toFixed(+(i.value.at(-1).cpuPct < 10))}%` : "—",
				sparklinePoints: (e, t, n = 80, r = 24) => e.map((i, a) => i[t] === null ? null : `${(a * (n / Math.max(1, e.length - 1))).toFixed(1)},${(r - Math.min(100, Math.max(0, i[t])) / 100 * r).toFixed(1)}`).filter(Boolean).join(" ")
			};
		})(M, () => x.jailCpu), ct = E(() => x.storageDriver === "zfs"), lt = b(!1), ut = b(""), dt = b(!1), N = !1;
		async function pt() {
			let e = await H(fo);
			N && (Object.assign(x, e.incusConfig), x.jailIpv6 = "none");
		}
		let y = 0;
		async function z() {
			let e = ++y;
			try {
				let t = await H(po);
				if (e !== y) return;
				c.value = t.incusHealthy, J.value = t.incusPluginHealth ?? null, M.value = t.jails, et();
			} catch {
				if (e !== y) return;
				c.value = !1, J.value = null;
			}
		}
		a(async () => {
			N = !0;
			try {
				if (await pt(), !N || (await z(), !N)) return;
				await Promise.all([lv(), hv()]);
			} catch (e) {
				if (!N) return;
				s.value = e instanceof Error ? e.message : String(e);
			} finally {
				N && (r.value = !1);
			}
			N && n.value === "jails" && ui();
		}), ee(n, (e) => {
			e === "jails" ? (z(), ui()) : di();
		});
		async function mt() {
			i.value = !0, s.value = null;
			try {
				let e = uo(x, {
					replacement: ut.value,
					clear: dt.value
				});
				await H(mo, { input: e }), (dt.value || ut.value) && (x.tsAuthKeyConfigured = !dt.value, ut.value = "", dt.value = !1), await z();
			} catch (e) {
				s.value = e instanceof Error ? e.message : String(e);
			} finally {
				i.value = !1;
			}
		}
		async function ht(e, t) {
			s.value = null;
			try {
				await H(ho, {
					name: e,
					action: t
				}), await z();
			} catch (e) {
				s.value = e instanceof Error ? e.message : String(e);
			}
		}
		async function gt(e) {
			if (confirm(`Delete container "${e}"? This cannot be undone.`)) {
				s.value = null;
				try {
					await H(go, { name: e }), await z();
				} catch (e) {
					s.value = e instanceof Error ? e.message : String(e);
				}
			}
		}
		let _t = b(!1);
		async function en() {
			if (confirm("Delete every stopped container? Running containers are never touched. This cannot be undone.")) {
				_t.value = !0, s.value = null;
				try {
					(await H("mutation { deleteStoppedJails }")).deleteStoppedJails.length === 0 && (s.value = "No stopped containers to delete."), await z();
				} catch (e) {
					s.value = e instanceof Error ? e.message : String(e);
				} finally {
					_t.value = !1;
				}
			}
		}
		async function I() {
			if (g.value.trim() && !te.value) {
				s.value = null;
				try {
					await H(_o, {
						name: g.value.trim(),
						image: ae.value || null,
						allowSudo: P.value
					}), g.value = "", P.value = !1, await z();
				} catch (e) {
					s.value = e instanceof Error ? e.message : String(e);
				}
			}
		}
		let L = b(!1), { detailsJailName: R, jailDetail: F, detailLoading: tn, detailError: B, editCpuLimit: nn, editMemoryLimit: rn, editWorkspacePath: an, toggleJailDetails: on, loadJailDetail: sn } = (
		// src/composables/useJailDetail.ts
		function(e) {
			let t = b(null), n = b(null), r = b(!1), i = b(""), a = b(""), o = b(""), s = b(""), c = 0;
			async function l(e) {
				let l = ++c;
				r.value = !0, i.value = "";
				try {
					let r = await H(es, { name: e });
					if (l !== c || t.value !== e) return;
					n.value = r.jailDetail, a.value = r.jailDetail.cpuLimit ?? "", o.value = r.jailDetail.memoryLimit ?? "", s.value = r.jailDetail.workspaceHostPath ?? "";
				} catch (n) {
					if (l !== c || t.value !== e) return;
					i.value = n instanceof Error ? n.message : String(n);
				} finally {
					l === c && (r.value = !1);
				}
			}
			return {
				detailsJailName: t,
				jailDetail: n,
				detailLoading: r,
				detailError: i,
				editCpuLimit: a,
				editMemoryLimit: o,
				editWorkspacePath: s,
				toggleJailDetails: async function(i) {
					e(), t.value === i ? (++c, t.value = null, n.value = null, r.value = !1) : (t.value = i, await l(i));
				},
				loadJailDetail: l
			};
		})(() => {
			tr(), hn.value = !1, G(), U.value = !1, mn.value = "", gn.value = "", _n.value = "", ar.value = "", W.value = null;
		});
		async function cn() {
			if (!R.value) return;
			let e = mr(nn.value);
			if (e) B.value = e;
			else {
				L.value = !0, B.value = "";
				try {
					await H(os, {
						name: R.value,
						cpu: nn.value.trim()
					}), await sn(R.value);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e);
				} finally {
					L.value = !1;
				}
			}
		}
		async function ln() {
			if (!R.value) return;
			let e = hr(rn.value);
			if (e) B.value = e;
			else {
				L.value = !0, B.value = "";
				try {
					await H(os, {
						name: R.value,
						memory: rn.value.trim()
					}), await sn(R.value);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e);
				} finally {
					L.value = !1;
				}
			}
		}
		async function un() {
			if (R.value) {
				nn.value = "", rn.value = "", L.value = !0, B.value = "";
				try {
					await H(os, {
						name: R.value,
						cpu: "",
						memory: ""
					}), await sn(R.value);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e);
				} finally {
					L.value = !1;
				}
			}
		}
		async function dn() {
			if (R.value && an.value.trim()) {
				L.value = !0, B.value = "";
				try {
					await H(is, {
						name: R.value,
						hostPath: an.value.trim()
					}), await sn(R.value);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e);
				} finally {
					L.value = !1;
				}
			}
		}
		async function fn() {
			if (R.value) {
				L.value = !0, B.value = "";
				try {
					await H(as, { name: R.value }), await sn(R.value);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e);
				} finally {
					L.value = !1;
				}
			}
		}
		let V = b(!1);
		async function pn() {
			if (R.value) {
				V.value = !0, B.value = "";
				try {
					await H(_s, { name: R.value }), await sn(R.value);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e);
				} finally {
					V.value = !1;
				}
			}
		}
		let mn = b(""), hn = b(!1), gn = b(""), _n = b(""), er = null;
		function tr() {
			er !== null && (er.stop(), er = null);
		}
		async function nr() {
			if (!R.value || !mn.value.trim()) return;
			let e = R.value;
			tr(), hn.value = !0, gn.value = "", _n.value = "";
			try {
				let t = (await H(ec, {
					name: e,
					formula: mn.value.trim()
				})).installHomebrewFormula;
				er = lo(async (n) => {
					try {
						let r = await H(tc, { id: t });
						if (!n.isActive() || R.value !== e) return;
						let i = r.homebrewInstallStatus;
						if (!i || i.status === "running") return;
						tr(), hn.value = !1, i.status === "success" ? (gn.value = i.message, mn.value = "") : _n.value = i.message;
					} catch (t) {
						if (!n.isActive() || R.value !== e) return;
						tr(), hn.value = !1, _n.value = t instanceof Error ? t.message : String(t);
					}
				}, co);
			} catch (e) {
				_n.value = e instanceof Error ? e.message : String(e), hn.value = !1;
			}
		}
		let rr = b(!1);
		async function ir() {
			if (R.value) {
				rr.value = !0, B.value = "";
				try {
					await H(ts, { name: R.value }), await sn(R.value);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e);
				} finally {
					rr.value = !1;
				}
			}
		}
		let ar = b(""), U = b(!1), W = b(null), or = null;
		function G() {
			or !== null && (or.stop(), or = null);
		}
		async function sr() {
			if (R.value && ar.value.trim()) {
				G(), U.value = !0, W.value = null, B.value = "";
				try {
					let e = (await H(ns, {
						name: R.value,
						command: ar.value.trim()
					})).startPrivilegedCommand, t = R.value;
					or = lo(async (n) => {
						try {
							let r = await H(rs, { id: e });
							if (!n.isActive() || R.value !== t) return;
							let i = r.privilegedCommandStatus;
							if (!i || i.status === "running") return;
							G(), U.value = !1, W.value = i;
						} catch (e) {
							if (!n.isActive() || R.value !== t) return;
							G(), U.value = !1, B.value = e instanceof Error ? e.message : String(e);
						}
					}, co);
				} catch (e) {
					B.value = e instanceof Error ? e.message : String(e), U.value = !1;
				}
			}
		}
		function cr(e) {
			return e.split(",").map((e) => e.trim()).filter((e) => e.length > 0);
		}
		let ur = /^[0-9a-fA-F:.]+\/\d{1,3}$/, dr = /^\d+(-\d+)?(,\d+(-\d+)?)*$/, fr = /^\d+(\.\d+)?(B|KB|MB|GB|TB|PB|KiB|MiB|GiB|TiB|PiB)?$/i, pr = /^[a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?$/;
		function mr(e) {
			return e.trim() ? dr.test(e.trim()) ? "" : `"${e}" doesn't look like a CPU limit — expected a core count (e.g. 2) or a set/range (e.g. 0-3).` : "";
		}
		function hr(e) {
			return e.trim() ? fr.test(e.trim()) ? "" : `"${e}" doesn't look like a memory limit — expected a byte count with an optional unit (e.g. 4GiB).` : "";
		}
		let gr = E(() => cr(x.aclBlock)), _r = E(() => cr(x.aclAllow)), ei = b(""), ti = b(""), ni = b(""), ii = b("");
		function oi() {
			let e = ei.value.trim();
			ni.value = "", e && (ur.test(e) ? gr.value.includes(e) ? ni.value = `${e} is already in the list.` : (x.aclBlock = [...gr.value, e].join(","), ei.value = "") : ni.value = `"${e}" doesn't look like a CIDR — expected e.g. 10.0.0.0/8 or fd00::/8.`);
		}
		function si() {
			let e = ti.value.trim();
			ii.value = "", e && (ur.test(e) ? _r.value.includes(e) ? ii.value = `${e} is already in the list.` : (x.aclAllow = [..._r.value, e].join(","), ti.value = "") : ii.value = `"${e}" doesn't look like a CIDR — expected e.g. 100.64.0.0/10 or fd00::/8.`);
		}
		function ci(e) {
			let t = e.split(".");
			if (t.length !== 4) return null;
			let n = 0;
			for (let e of t) {
				if (!/^\d{1,3}$/.test(e)) return null;
				let t = Number(e);
				if (t < 0 || t > 255) return null;
				n = n << 8 | t;
			}
			return n >>> 0;
		}
		let li = null;
		function ui() {
			di(), li = lo(z, h1);
		}
		function di() {
			li !== null && (li.stop(), li = null);
		}
		let fi = [
			{
				value: "debian",
				label: "Debian"
			},
			{
				value: "ubuntu",
				label: "Ubuntu"
			},
			{
				value: "alpinelinux",
				label: "Alpine Linux"
			},
			{
				value: "rockylinux",
				label: "Rocky Linux"
			},
			{
				value: "almalinux",
				label: "AlmaLinux"
			},
			{
				value: "fedora",
				label: "Fedora"
			}
		], pi = {
			debian: [
				{
					value: "bookworm",
					label: "Bookworm (12, oldstable)"
				},
				{
					value: "trixie",
					label: "Trixie (13, stable)"
				},
				{
					value: "sid",
					label: "Sid (unstable)"
				}
			],
			ubuntu: [
				{
					value: "jammy",
					label: "Jammy (22.04 LTS)"
				},
				{
					value: "noble",
					label: "Noble (24.04 LTS)"
				},
				{
					value: "resolute",
					label: "Resolute (26.04 LTS)"
				}
			],
			alpinelinux: [
				{
					value: "3.21",
					label: "3.21"
				},
				{
					value: "3.22",
					label: "3.22"
				},
				{
					value: "3.23",
					label: "3.23"
				},
				{
					value: "3.24",
					label: "3.24 (latest stable)"
				},
				{
					value: "edge",
					label: "Edge (rolling)"
				}
			],
			rockylinux: [{
				value: "9",
				label: "9"
			}, {
				value: "10",
				label: "10 (latest)"
			}],
			almalinux: [{
				value: "9",
				label: "9"
			}, {
				value: "10",
				label: "10 (latest)"
			}],
			fedora: [{
				value: "41",
				label: "41"
			}, {
				value: "44",
				label: "44 (latest)"
			}]
		}, mi = {
			debian: [
				{
					key: "build-tools",
					label: "Build tools",
					packages: ["build-essential"]
				},
				{
					key: "git",
					label: "Git",
					packages: ["git"]
				},
				{
					key: "python3",
					label: "Python 3",
					packages: [
						"python3",
						"python3-pip",
						"python3-venv"
					]
				},
				{
					key: "nodejs",
					label: "Node.js",
					packages: ["nodejs", "npm"]
				},
				{
					key: "curl",
					label: "curl",
					packages: ["curl"]
				},
				{
					key: "openssh-server",
					label: "OpenSSH server",
					packages: ["openssh-server"]
				},
				{
					key: "sudo",
					label: "sudo",
					packages: ["sudo"]
				},
				{
					key: "ca-certificates",
					label: "CA certificates",
					packages: ["ca-certificates"]
				}
			],
			ubuntu: [
				{
					key: "build-tools",
					label: "Build tools",
					packages: ["build-essential"]
				},
				{
					key: "git",
					label: "Git",
					packages: ["git"]
				},
				{
					key: "python3",
					label: "Python 3",
					packages: [
						"python3",
						"python3-pip",
						"python3-venv"
					]
				},
				{
					key: "nodejs",
					label: "Node.js",
					packages: ["nodejs", "npm"]
				},
				{
					key: "curl",
					label: "curl",
					packages: ["curl"]
				},
				{
					key: "openssh-server",
					label: "OpenSSH server",
					packages: ["openssh-server"]
				},
				{
					key: "sudo",
					label: "sudo",
					packages: ["sudo"]
				},
				{
					key: "ca-certificates",
					label: "CA certificates",
					packages: ["ca-certificates"]
				}
			],
			alpinelinux: [
				{
					key: "build-tools",
					label: "Build tools",
					packages: ["build-base"]
				},
				{
					key: "git",
					label: "Git",
					packages: ["git"]
				},
				{
					key: "python3",
					label: "Python 3",
					packages: ["python3", "py3-pip"]
				},
				{
					key: "curl",
					label: "curl",
					packages: ["curl"]
				},
				{
					key: "openssh-server",
					label: "OpenSSH server",
					packages: ["openssh"]
				},
				{
					key: "sudo",
					label: "sudo",
					packages: ["sudo"]
				},
				{
					key: "ca-certificates",
					label: "CA certificates",
					packages: ["ca-certificates"]
				}
			],
			rockylinux: [
				{
					key: "build-tools",
					label: "Build tools",
					packages: [
						"gcc",
						"gcc-c++",
						"make"
					]
				},
				{
					key: "git",
					label: "Git",
					packages: ["git"]
				},
				{
					key: "python3",
					label: "Python 3",
					packages: ["python3", "python3-pip"]
				},
				{
					key: "curl",
					label: "curl",
					packages: ["curl"]
				},
				{
					key: "openssh-server",
					label: "OpenSSH server",
					packages: ["openssh-server"]
				},
				{
					key: "sudo",
					label: "sudo",
					packages: ["sudo"]
				},
				{
					key: "ca-certificates",
					label: "CA certificates",
					packages: ["ca-certificates"]
				}
			],
			almalinux: [
				{
					key: "build-tools",
					label: "Build tools",
					packages: [
						"gcc",
						"gcc-c++",
						"make"
					]
				},
				{
					key: "git",
					label: "Git",
					packages: ["git"]
				},
				{
					key: "python3",
					label: "Python 3",
					packages: ["python3", "python3-pip"]
				},
				{
					key: "curl",
					label: "curl",
					packages: ["curl"]
				},
				{
					key: "openssh-server",
					label: "OpenSSH server",
					packages: ["openssh-server"]
				},
				{
					key: "sudo",
					label: "sudo",
					packages: ["sudo"]
				},
				{
					key: "ca-certificates",
					label: "CA certificates",
					packages: ["ca-certificates"]
				}
			],
			fedora: [
				{
					key: "build-tools",
					label: "Build tools",
					packages: [
						"gcc",
						"gcc-c++",
						"make"
					]
				},
				{
					key: "git",
					label: "Git",
					packages: ["git"]
				},
				{
					key: "python3",
					label: "Python 3",
					packages: ["python3", "python3-pip"]
				},
				{
					key: "curl",
					label: "curl",
					packages: ["curl"]
				},
				{
					key: "openssh-server",
					label: "OpenSSH server",
					packages: ["openssh-server"]
				},
				{
					key: "sudo",
					label: "sudo",
					packages: ["sudo"]
				},
				{
					key: "ca-certificates",
					label: "CA certificates",
					packages: ["ca-certificates"]
				}
			]
		}, K = b("debian"), q = b(""), hi = b(""), gi = b(""), _i = E(() => K.value === g1), ea = E(() => q.value === _1), ta = E(() => _i.value ? hi.value : K.value), na = E(() => ea.value ? gi.value : q.value), ra = E(() => pi[K.value] ?? []);
		ee(K, () => {
			let e = pi[K.value];
			q.value = e && e.length > 0 ? e[0].value : _1, gi.value = "";
		});
		{
			let e = pi[K.value];
			q.value = e && e.length > 0 ? e[0].value : _1;
		}
		let ia = b(""), aa = b(""), oa = b(!1), sa = b(null), ca = b([]), la = b(null), ua = b(!1);
		function da() {
			let e = ia.value.split(/[\n,]/).map((e) => e.trim()).filter((e) => e.length > 0);
			return Array.from(/* @__PURE__ */ new Set([...Array.from(Y), ...e]));
		}
		let fa = b(""), pa = b([]), ma = b([]), ha = b(!1), ga = b(null), u = null, eo = 0, Y = f(/* @__PURE__ */ new Set()), X = f(/* @__PURE__ */ new Map()), to = {
			apt: "apt",
			npm: "npm",
			pypi: "PyPI",
			brew: "brew"
		};
		function ro() {
			u && clearTimeout(u), u = null, ++eo, fa.value.trim().length < 2 ? (pa.value = [], ma.value = [], ga.value = null) : u = setTimeout(io, e0);
		}
		ee(fa, ro), ee(K, () => {
			Y.clear(), X.clear(), ro();
		});
		async function io() {
			let e = fa.value.trim();
			if (e.length < 2) return;
			let t = eo;
			ha.value = !0, ga.value = null;
			try {
				let n = await H(ls, {
					query: e,
					distro: ta.value,
					release: na.value
				});
				if (t !== eo) return;
				pa.value = n.searchAllPackages.results, ma.value = n.searchAllPackages.errors;
			} catch (e) {
				if (t !== eo) return;
				ga.value = e instanceof Error ? e.message : String(e), pa.value = [], ma.value = [];
			} finally {
				t === eo && (ha.value = !1);
			}
		}
		function ao(e) {
			let t = mi[K.value]?.find((t) => t.key === e);
			if (t) for (let e of t.packages) Y.add(e);
		}
		function oo(e) {
			return e.ecosystem === "apt" ? Y.has(e.name) : e.ecosystem === "npm" ? X.has(`npm:${e.name}`) : e.ecosystem === "pypi" && X.has(`pypi:${e.name}`);
		}
		function t0(e, t) {
			fi.some((t) => t.value === e) ? (K.value = e, (pi[e] ?? []).some((e) => e.value === t) ? (q.value = t, gi.value = "") : (q.value = _1, gi.value = t)) : (K.value = g1, hi.value = e, q.value = _1, gi.value = t);
		}
		function n0() {
			la.value = null;
		}
		function r0(e) {
			let t = e.toLowerCase();
			return t.includes("/node") ? "nodejs" : t.includes("/python") ? "python3" : null;
		}
		function i0(e) {
			let t = JSON.parse(e.replace(/\/\/.*$/gm, "").replace(/,(\s*[}\]])/g, "$1")), n = {
				distroSet: !1,
				packagesAdded: [],
				commandsAdded: [],
				skipped: []
			};
			if (n0(), Y.clear(), X.clear(), ia.value = "", typeof t.image == "string") {
				let e = function(e) {
					let t = e.toLowerCase(), n = (e) => e.find((e) => t.includes(e));
					if (t.includes("alpine")) {
						let e = t.match(/(\d+\.\d+)/)?.[1];
						return {
							distro: "alpinelinux",
							release: e && pi.alpinelinux.some((t) => t.value === e) ? e : "3.24"
						};
					}
					if (t.includes("fedora")) {
						let e = t.match(/fedora[:\-](\d+)/)?.[1];
						return {
							distro: "fedora",
							release: e && pi.fedora.some((t) => t.value === e) ? e : "44"
						};
					}
					if (t.includes("rockylinux") || t.includes("rocky")) {
						let e = t.match(/(\d+)/)?.[1];
						return {
							distro: "rockylinux",
							release: e === "9" || e === "10" ? e : "10"
						};
					}
					if (t.includes("almalinux") || t.includes("alma")) {
						let e = t.match(/(\d+)/)?.[1];
						return {
							distro: "almalinux",
							release: e === "9" || e === "10" ? e : "10"
						};
					}
					let r = n([
						"jammy",
						"noble",
						"resolute",
						"focal",
						"bionic"
					]);
					if (t.includes("ubuntu") || r) return {
						distro: "ubuntu",
						release: r && pi.ubuntu.some((e) => e.value === r) ? r : "noble"
					};
					let i = n([
						"bookworm",
						"trixie",
						"sid",
						"bullseye",
						"buster"
					]);
					return t.includes("debian") || i || t.startsWith("node:") || t.startsWith("python:") || t.includes("/node") || t.includes("/python") ? {
						distro: "debian",
						release: i && pi.debian.some((e) => e.value === i) ? i : "bookworm"
					} : null;
				}(t.image);
				e ? (t0(e.distro, e.release), n.distroSet = !0) : n.skipped.push(`image "${t.image}" — couldn't infer a matching distro/release, pick manually`);
			} else t.build && n.skipped.push("\"build.dockerfile\" — Dockerfile-based devcontainers aren't translated, pick a distro/release manually");
			if (t.features && typeof t.features == "object") for (let e of Object.keys(t.features)) {
				let t = r0(e);
				if (t) {
					let e = mi[K.value]?.find((e) => e.key === t);
					if (e) {
						for (let t of e.packages) Y.has(t) || (Y.add(t), n.packagesAdded.push(t));
						continue;
					}
				}
				if (e.includes("/git")) Y.has("git") || (Y.add("git"), n.packagesAdded.push("git"));
				else if (e.includes("/common-utils")) for (let e of [
					"curl",
					"sudo",
					"ca-certificates"
				]) Y.has(e) || (Y.add(e), n.packagesAdded.push(e));
				else n.skipped.push(`feature "${e}" — not recognized, add its packages manually if needed`);
			}
			let r = [["postCreateCommand", t.postCreateCommand], ["postStartCommand", t.postStartCommand]];
			for (let [e, t] of r) t && (Array.isArray(t) ? t.map(String) : [String(t)]).forEach((t, r) => {
				let i = `devcontainer:${e}:${r}`;
				X.set(i, t), n.commandsAdded.push(t);
			});
			return (t.remoteUser || t.containerUser) && n.skipped.push(`remoteUser/containerUser "${t.remoteUser ?? t.containerUser}" — not mapped, this plugin uses one fixed agent user (Config → Jail Defaults)`), (t.forwardPorts || t.mounts || t.workspaceFolder) && n.skipped.push("forwardPorts/mounts/workspaceFolder — IDE/runtime concerns, not applicable to image building"), n;
		}
		let a0 = b(null), o0 = b(null), s0 = b(null);
		function c0() {
			s0.value?.click();
		}
		function l0(e) {
			let t = e.target.files?.[0];
			if (!t) return;
			a0.value = null, o0.value = null;
			let n = new FileReader();
			n.onload = () => {
				try {
					o0.value = i0(String(n.result));
				} catch (e) {
					a0.value = e instanceof Error ? e.message : String(e);
				}
			}, n.onerror = () => {
				a0.value = "Failed to read the file.";
			}, n.readAsText(t), e.target.value = "";
		}
		function u0() {
			ao("build-tools"), Y.has("curl") || Y.add("curl"), Y.has("ca-certificates") || Y.add("ca-certificates"), X.set("mise:env", "export MISE_DATA_DIR=/opt/mise MISE_CONFIG_DIR=/etc/mise"), X.set("mise:install", "curl https://mise.run | MISE_INSTALL_PATH=/usr/local/bin/mise sh"), X.set("mise:profile", "printf 'export MISE_DATA_DIR=/opt/mise MISE_CONFIG_DIR=/etc/mise\\neval \"$(/usr/local/bin/mise activate bash)\"\\n' > /etc/profile.d/mise.sh && chmod +x /etc/profile.d/mise.sh");
		}
		function d0(e) {
			if (e.length === 0) return [];
			u0();
			let t = e.map((e) => `${e.tool}@${e.version}`);
			return X.set("mise:use-tools", `mise use -g ${t.join(" ")}`), t;
		}
		async function f0(e) {
			let t = function(e) {
				let t = e?.tools;
				if (!t || typeof t != "object") return [];
				let n = [];
				for (let [e, r] of Object.entries(t)) typeof r == "string" ? n.push({
					tool: e,
					version: r
				}) : Array.isArray(r) && typeof r[0] == "string" ? n.push({
					tool: e,
					version: r[0]
				}) : r && typeof r == "object" && typeof r.version == "string" && n.push({
					tool: e,
					version: r.version
				});
				return n;
			}((await import("./incus-settings-dist-WEdLNDhQ.js")).parse(e));
			if (t.length === 0) throw Error("No [tools] entries found in this mise.toml.");
			return { toolsAdded: d0(t) };
		}
		function p0(e) {
			let t = function(e) {
				let t = [];
				for (let n of e.split("\n")) {
					let e = n.split("#")[0].trim();
					if (!e) continue;
					let [r, i] = e.split(/\s+/);
					r && i && t.push({
						tool: r,
						version: i
					});
				}
				return t;
			}(e);
			if (t.length === 0) throw Error("No tool/version lines found in this .tool-versions file.");
			return { toolsAdded: d0(t) };
		}
		let m0 = b(null), h0 = b(null), g0 = b(null), _0 = b(null);
		function ev(e, t) {
			let n = e.target.files?.[0];
			if (!n) return;
			m0.value = null, h0.value = null;
			let r = new FileReader();
			r.onload = async () => {
				try {
					let e = t === "toml" ? await f0(String(r.result)) : p0(String(r.result));
					h0.value = e.toolsAdded;
				} catch (e) {
					m0.value = e instanceof Error ? e.message : String(e);
				}
			}, r.onerror = () => {
				m0.value = "Failed to read the file.";
			}, r.readAsText(n), e.target.value = "";
		}
		let tv = b(""), nv = b("");
		function rv() {
			let e = tv.value.trim();
			if (!e) return;
			u0(), Y.has("git") || Y.add("git");
			let t = nv.value.trim(), n = t ? `git clone --depth 1 --branch ${t} ${e} /opt/dotfiles-src` : `git clone --depth 1 ${e} /opt/dotfiles-src`;
			X.set("mise:dotfiles-clone", n), X.set("mise:dotfiles-bootstrap", "cp /opt/dotfiles-src/mise.toml /opt/dotfiles-src/.mise.toml /etc/mise/config.d/dotfiles.toml 2>/dev/null; MISE_EXPERIMENTAL=1 mise bootstrap --yes || true");
		}
		function iv() {
			X.delete("mise:dotfiles-clone"), X.delete("mise:dotfiles-bootstrap"), tv.value = "", nv.value = "";
		}
		let av = b([]), ov = b(""), sv = b(!1), cv = b(null);
		async function lv() {
			let e = await H(ds);
			N && (av.value = e.builderPresets);
		}
		async function uv() {
			let e = ov.value.trim();
			if (e) {
				cv.value = null, sv.value = !0;
				try {
					await H(fs, { input: {
						name: e,
						distro: ta.value.trim(),
						release: na.value.trim(),
						packages: da()
					} }), ov.value = "", await lv();
				} catch (e) {
					cv.value = e instanceof Error ? e.message : String(e);
				} finally {
					sv.value = !1;
				}
			}
		}
		async function dv(e) {
			cv.value = null;
			try {
				await H(ps, { name: e }), await lv();
			} catch (e) {
				cv.value = e instanceof Error ? e.message : String(e);
			}
		}
		let fv = b([]), pv = b(null), mv = b(null);
		async function hv() {
			let e = await H(ms);
			N && (fv.value = e.jailImages);
		}
		async function gv(e) {
			if (e.isMaster) return;
			pv.value = null, mv.value = e.alias;
			let t = fv.value.find((e) => e.isMaster)?.alias ?? null;
			try {
				await H(hs, {
					alias: e.alias,
					isMaster: !0
				}), await H(mo, { input: { jailImage: e.alias } }), await Promise.all([hv(), pt()]);
			} catch (n) {
				await Promise.allSettled([t ? H(hs, {
					alias: t,
					isMaster: !0
				}) : H(hs, {
					alias: e.alias,
					isMaster: !1
				})]), await Promise.allSettled([hv(), pt()]), pv.value = n instanceof Error ? n.message : String(n);
			} finally {
				mv.value = null;
			}
		}
		let _v = b(null);
		async function ey(e) {
			if (confirm(`Delete image "${e.alias}"? This removes it from Incus and cannot be undone.`)) {
				pv.value = null, _v.value = e.alias;
				try {
					await H(cs, { alias: e.alias }), fv.value = fv.value.filter((t) => t.alias !== e.alias), la.value === e.alias && n0();
				} catch (e) {
					pv.value = e instanceof Error ? e.message : String(e);
				} finally {
					_v.value = null;
				}
			}
		}
		let ty = b(!1), ny = b("");
		async function ry() {
			ty.value = !0, pv.value = null, ny.value = "";
			try {
				let e = await H(gs);
				e.pruneStaleImageRecords.length === 0 ? ny.value = "Nothing to prune — every saved image still exists in Incus." : (ny.value = `Untracked ${e.pruneStaleImageRecords.length}: ${e.pruneStaleImageRecords.join(", ")}`, fv.value = fv.value.filter((t) => !e.pruneStaleImageRecords.includes(t.alias)));
			} catch (e) {
				pv.value = e instanceof Error ? e.message : String(e);
			} finally {
				ty.value = !1;
			}
		}
		function iy(e) {
			e.intervalId !== null && (e.intervalId.stop(), e.intervalId = null);
		}
		function ay(e) {
			e.intervalId = lo(async (t) => {
				try {
					let n = await H(us, { buildId: e.buildId });
					if (!t.isActive()) return;
					if (e.status = n.jailImageBuildStatus, e.status?.status === "success") {
						iy(e);
						try {
							await hv();
						} catch (e) {
							pv.value = e instanceof Error ? e.message : String(e);
						}
					} else e.status?.status === "failed" && iy(e);
				} catch (n) {
					if (!t.isActive()) return;
					e.error = n instanceof Error ? n.message : String(n), iy(e);
				}
			}, co);
		}
		async function oy() {
			sa.value = null;
			let e = ta.value.trim(), t = na.value.trim(), n = aa.value.trim(), r = da();
			if (!e || !t || !n) sa.value = "Distro, release, and alias are required.";
			else {
				oa.value = !0;
				try {
					let i = {
						buildId: (await H(ss, {
							distro: e,
							release: t,
							packages: r,
							alias: n,
							basedOn: la.value || null,
							postInstallCommands: Array.from(X.values())
						})).buildJailImage,
						distro: e,
						release: t,
						alias: n,
						status: null,
						error: null,
						intervalId: null
					};
					ca.value.unshift(i), ay(ca.value[0]);
					let a = pi[K.value];
					q.value = a && a.length > 0 ? a[0].value : _1, gi.value = "", aa.value = "", ia.value = "", Y.clear(), X.clear(), pa.value = [], fa.value = "", h0.value = null, m0.value = null, tv.value = "", nv.value = "", n0();
				} catch (e) {
					sa.value = e instanceof Error ? e.message : String(e);
				} finally {
					oa.value = !1;
				}
			}
		}
		return ne(() => {
			N = !1, ++y, ++eo;
			for (let e of ca.value) iy(e);
			di(), tr(), G(), u && clearTimeout(u);
		}), (e, a) => (m(), p("div", nc, [r.value ? (m(), p("div", rc, "Loading incus configuration…")) : (m(), p(D, { key: 1 }, [
			s.value ? (m(), p("div", ic, w(s.value), 1)) : C("", !0),
			d.value ? (m(), p("div", ac, [
				a[51] ||= j("p", { class: "font-semibold" }, "Container environment setup did not finish.", -1),
				j("p", oc, w(J.value?.message), 1),
				a[52] ||= j("p", { class: "mt-1 text-muted-foreground" }, " Running containers keep the network, firewall and profile settings last applied, and recent changes to incus.cfg may not be in force. Fix the cause, then press Apply on the Config tab. ", -1)
			])) : C("", !0),
			j("header", sc, [a[54] ||= pe("<svg width=\"14\" height=\"20\" viewBox=\"0 0 10 14\" fill=\"none\" aria-hidden=\"true\" class=\"shrink-0 text-foreground\"><path d=\"M5 0L9 2.5L5 5L1 2.5Z\" fill=\"currentColor\" opacity=\"0.95\"></path><path d=\"M5 3L9 5.5L5 8L1 5.5Z\" fill=\"currentColor\" opacity=\"0.7\"></path><path d=\"M5 6L9 8.5L5 11L1 8.5Z\" fill=\"currentColor\" opacity=\"0.45\"></path><path d=\"M5 9L9 11.5L5 14L1 11.5Z\" fill=\"currentColor\" opacity=\"0.25\"></path></svg><span class=\"text-sm font-semibold tracking-[0.14em] uppercase\">Incus</span><span class=\"text-xs text-muted-foreground\">dev containers</span>", 3), j("div", cc, [_(v(rt), { variant: d.value ? "orange" : c.value ? "green" : "red" }, {
				default: h(() => [T(w(d.value ? "Degraded" : c.value ? "Reachable" : "Not running"), 1)]),
				_: 1
			}, 8, ["variant"]), _(v(k), {
				size: "sm",
				variant: "outline",
				onClick: z
			}, {
				default: h(() => [...a[53] ||= [T("Refresh", -1)]]),
				_: 1
			})])]),
			_(so, {
				modelValue: n.value,
				"onUpdate:modelValue": a[0] ||= (e) => n.value = e
			}, null, 8, ["modelValue"]),
			n.value === "builder" ? (m(), p("section", lc, [
				j("div", uc, [j("div", null, [a[79] ||= j("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Starting points", -1), j("div", dc, [
					a[78] ||= j("h3", { class: "mb-2 text-sm font-semibold" }, "Presets", -1),
					cv.value ? (m(), p("p", fc, w(cv.value), 1)) : C("", !0),
					av.value.length === 0 ? (m(), p("p", pc, "Save the form below as a preset to reuse it later.")) : (m(), p("div", mc, [(m(!0), p(D, null, A(av.value, (e) => (m(), p("div", {
						key: e.name,
						class: "flex items-center gap-2 rounded-md border border-border px-2.5 py-1.5 text-xs"
					}, [
						j("button", {
							type: "button",
							class: "cursor-pointer font-medium hover:text-primary",
							onClick: (t) => function(e) {
								t0(e.distro, e.release), ia.value = e.packages.join("\n"), aa.value = "", n0();
							}(e)
						}, w(e.name), 9, hc),
						j("span", gc, w(e.distro) + "/" + w(e.release), 1),
						j("button", {
							type: "button",
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							"aria-label": "Delete preset",
							onClick: (t) => dv(e.name)
						}, "✕", 8, _c)
					]))), 128))])),
					j("div", el, [
						_(v(Q), {
							for: "new-preset-name",
							class: "sr-only"
						}, {
							default: h(() => [...a[55] ||= [T("Preset name", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "new-preset-name",
							modelValue: ov.value,
							"onUpdate:modelValue": a[1] ||= (e) => ov.value = e,
							placeholder: "Preset name",
							class: "w-56"
						}, null, 8, ["modelValue"]),
						_(v(k), {
							size: "sm",
							variant: "outline",
							disabled: sv.value || !ov.value.trim(),
							onClick: uv
						}, {
							default: h(() => [T(w(sv.value ? "Saving…" : "Save as preset"), 1)]),
							_: 1
						}, 8, ["disabled"])
					]),
					_(v($), null, {
						default: h(() => [...a[56] ||= [T(" Saves distro, release, and the current package/tool list — not the alias, since that should stay unique per build. Saving under a name that already exists overwrites it. ", -1)]]),
						_: 1
					}),
					j("div", tl, [
						j("div", nl, [a[57] ||= j("h3", { class: "text-sm font-semibold" }, "Saved images", -1), fv.value.length > 0 ? (m(), S(v(k), {
							key: 0,
							size: "sm",
							variant: "outline",
							disabled: ty.value,
							onClick: ry
						}, {
							default: h(() => [T(w(ty.value ? "Checking…" : "Prune stale records"), 1)]),
							_: 1
						}, 8, ["disabled"])) : C("", !0)]),
						pv.value ? (m(), p("p", rl, w(pv.value), 1)) : C("", !0),
						ny.value ? (m(), p("p", il, w(ny.value), 1)) : C("", !0),
						fv.value.length === 0 ? (m(), p("p", al, " No images built yet — the first one you build can become the golden master. ")) : (m(), p("div", ol, [(m(!0), p(D, null, A([...fv.value].sort((e, t) => +!!t.isMaster - !!e.isMaster), (e) => {
							var t;
							return m(), p("div", {
								key: e.alias,
								class: O(["flex items-center gap-3 rounded-md border px-3 py-2", e.isMaster ? "border-primary bg-primary/5" : "border-border"])
							}, [
								j("div", sl, [j("div", cl, [
									j("span", ll, w(e.alias), 1),
									e.isMaster ? (m(), S(v(rt), {
										key: 0,
										variant: "orange"
									}, {
										default: h(() => [...a[58] ||= [T("Golden master", -1)]]),
										_: 1
									})) : C("", !0),
									j("span", ul, w(e.distro) + "/" + w(e.release), 1)
								]), j("p", dl, w((t = e.packages).length === 0 ? "no packages" : t.join(", ")), 1)]),
								_(v(k), {
									size: "sm",
									variant: "outline",
									disabled: e.isMaster || mv.value === e.alias,
									onClick: (t) => gv(e),
									title: e.isMaster ? "Current launch default; choose another image to replace it" : "New containers launch from this image by default"
								}, {
									default: h(() => [T(w(e.isMaster ? "Default" : "Set as default"), 1)]),
									_: 2
								}, 1032, [
									"disabled",
									"onClick",
									"title"
								]),
								_(v(k), {
									size: "sm",
									variant: "secondary",
									onClick: (t) => function(e) {
										t0(e.distro, e.release), ia.value = e.packages.join("\n"), aa.value = "", la.value = e.alias;
									}(e)
								}, {
									default: h(() => [...a[59] ||= [T("Build variant", -1)]]),
									_: 1
								}, 8, ["onClick"]),
								_(v(k), {
									size: "sm",
									variant: "destructive",
									disabled: _v.value === e.alias,
									onClick: (t) => ey(e)
								}, {
									default: h(() => [...a[60] ||= [T("Delete", -1)]]),
									_: 1
								}, 8, ["disabled", "onClick"])
							], 2);
						}), 128))])),
						_(v($), null, {
							default: h(() => [...a[61] ||= [T(" Only one image can be the golden master at a time — marking a new one unmarks the previous. Marking it also sets it as the default image new containers launch from (Config → Container Defaults), so this is more than a label. \"Build variant\" pre-fills the form from that image's distro/release/packages so you can edit, extend, or strip it down before building a new one. \"Prune stale records\" checks every saved image still actually exists in Incus and untracks any that don't — useful if one was deleted directly via the incus CLI instead of through here. ", -1)]]),
							_: 1
						})
					]),
					j("div", fl, [j("button", {
						type: "button",
						"aria-expanded": ua.value,
						"aria-controls": "config-import-panel",
						class: "flex w-full cursor-pointer items-center gap-1.5 text-left text-sm font-semibold",
						onClick: a[2] ||= (e) => ua.value = !ua.value
					}, [
						j("span", { class: O(["text-muted-foreground transition-transform", ua.value ? "rotate-90" : ""]) }, "▸", 2),
						a[62] ||= T(" Import from a config file ", -1),
						a[63] ||= j("span", { class: "font-normal text-xs text-muted-foreground" }, "devcontainer.json, mise.toml, .tool-versions", -1)
					], 8, pl), ua.value ? (m(), p("div", ml, [
						j("div", null, [
							a[68] ||= j("p", { class: "mb-2 text-xs text-muted-foreground" }, " devcontainer.json — maps the base image and recognized features to real packages; anything that isn't applicable to image building is reported, not silently dropped. ", -1),
							j("input", {
								ref_key: "devcontainerFileInput",
								ref: s0,
								type: "file",
								accept: ".json,application/json",
								class: "hidden",
								onChange: l0
							}, null, 544),
							_(v(k), {
								size: "sm",
								variant: "outline",
								onClick: c0
							}, {
								default: h(() => [...a[64] ||= [T("Choose devcontainer.json…", -1)]]),
								_: 1
							}),
							a0.value ? (m(), p("p", hl, w(a0.value), 1)) : C("", !0),
							o0.value ? (m(), p("div", gl, [
								o0.value.distroSet ? (m(), p("p", _l, [...a[65] ||= [
									T("Distro/release set from ", -1),
									j("span", { class: "font-mono" }, "image", -1),
									T(".", -1)
								]])) : C("", !0),
								o0.value.packagesAdded.length > 0 ? (m(), p("p", eu, [a[66] ||= T(" Packages added: ", -1), j("span", tu, w(o0.value.packagesAdded.join(", ")), 1)])) : C("", !0),
								o0.value.commandsAdded.length > 0 ? (m(), p("p", nu, w(o0.value.commandsAdded.length) + " lifecycle command(s) added below — review before building. ", 1)) : C("", !0),
								o0.value.skipped.length > 0 ? (m(), p("div", ru, [a[67] ||= j("p", { class: "text-muted-foreground" }, "Skipped (review manually):", -1), j("ul", iu, [(m(!0), p(D, null, A(o0.value.skipped, (e) => (m(), p("li", { key: e }, w(e), 1))), 128))])])) : C("", !0)
							])) : C("", !0)
						]),
						j("div", au, [
							a[73] ||= j("p", { class: "mb-2 text-xs text-muted-foreground" }, [
								T(" mise.toml / .tool-versions — pins exact tool versions by baking in "),
								j("span", { class: "font-mono" }, "mise"),
								T(" itself as a post-install step, wired system-wide so the container's actual runtime user can use the tools too. ")
							], -1),
							j("input", {
								ref_key: "miseTomlFileInput",
								ref: g0,
								type: "file",
								accept: ".toml,application/toml",
								class: "hidden",
								onChange: a[3] ||= (e) => ev(e, "toml")
							}, null, 544),
							j("input", {
								ref_key: "toolVersionsFileInput",
								ref: _0,
								type: "file",
								accept: ".tool-versions,text/plain",
								class: "hidden",
								onChange: a[4] ||= (e) => ev(e, "tool-versions")
							}, null, 544),
							j("div", ou, [_(v(k), {
								size: "sm",
								variant: "outline",
								onClick: a[5] ||= (e) => g0.value?.click()
							}, {
								default: h(() => [...a[69] ||= [T("Choose mise.toml…", -1)]]),
								_: 1
							}), _(v(k), {
								size: "sm",
								variant: "outline",
								onClick: a[6] ||= (e) => _0.value?.click()
							}, {
								default: h(() => [...a[70] ||= [T("Choose .tool-versions…", -1)]]),
								_: 1
							})]),
							m0.value ? (m(), p("p", su, w(m0.value), 1)) : C("", !0),
							h0.value ? (m(), p("p", cu, [
								a[71] ||= T(" Tools pinned: ", -1),
								j("span", lu, w(h0.value.join(", ")), 1),
								a[72] ||= T(" — see the setup commands below. ", -1)
							])) : C("", !0)
						]),
						j("div", uu, [
							_(v(Q), {
								for: "dotfiles-repo",
								class: "mb-1 block"
							}, {
								default: h(() => [...a[74] ||= [T("Bootstrap dotfiles from a repo", -1)]]),
								_: 1
							}),
							a[77] ||= j("p", { class: "mb-2 text-xs text-muted-foreground" }, [
								T(" Experimental — clones the repo and hands off to "),
								j("span", { class: "font-mono" }, "mise bootstrap"),
								T(", which only applies dotfiles if that repo's own mise config declares them. ")
							], -1),
							j("div", du, [
								_(v(Z), {
									id: "dotfiles-repo",
									modelValue: tv.value,
									"onUpdate:modelValue": a[7] ||= (e) => tv.value = e,
									class: "w-72 font-mono",
									placeholder: "git@github.com:you/dotfiles.git"
								}, null, 8, ["modelValue"]),
								_(v(Z), {
									modelValue: nv.value,
									"onUpdate:modelValue": a[8] ||= (e) => nv.value = e,
									"aria-label": "Dotfiles branch or tag (optional)",
									class: "w-32 font-mono",
									placeholder: "branch (optional)"
								}, null, 8, ["modelValue"]),
								_(v(k), {
									size: "sm",
									variant: "outline",
									disabled: !tv.value.trim(),
									onClick: rv
								}, {
									default: h(() => [...a[75] ||= [T("Add bootstrap", -1)]]),
									_: 1
								}, 8, ["disabled"]),
								X.has("mise:dotfiles-clone") ? (m(), S(v(k), {
									key: 0,
									size: "sm",
									variant: "outline",
									onClick: iv
								}, {
									default: h(() => [...a[76] ||= [T("Remove", -1)]]),
									_: 1
								})) : C("", !0)
							])
						])
					])) : C("", !0)])
				])]), j("div", null, [a[96] ||= j("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Build", -1), j("div", fu, [
					a[95] ||= j("h3", { class: "mb-4 text-base font-semibold" }, "Build container image", -1),
					sa.value ? (m(), p("div", pu, w(sa.value), 1)) : C("", !0),
					la.value ? (m(), p("div", mu, [j("span", null, [a[80] ||= T("Building variant of: ", -1), j("span", hu, w(la.value), 1)]), j("button", {
						type: "button",
						class: "ml-auto cursor-pointer text-muted-foreground hover:text-foreground",
						onClick: n0
					}, " ✕ Clear ")])) : C("", !0),
					j("div", gu, [
						_(v(Q), { for: "builder-distro" }, {
							default: h(() => [...a[81] ||= [T("Distro", -1)]]),
							_: 1
						}),
						j("div", _u, [_(v(no), {
							id: "builder-distro",
							modelValue: K.value,
							"onUpdate:modelValue": a[9] ||= (e) => K.value = e,
							class: "w-48"
						}, {
							default: h(() => [(m(), p(D, null, A(fi, (e) => j("option", {
								key: e.value,
								value: e.value
							}, w(e.label), 9, ed)), 64)), j("option", { value: g1 }, "Other… (custom)")]),
							_: 1
						}, 8, ["modelValue"]), _i.value ? (m(), S(v(Z), {
							key: 0,
							id: "builder-custom-distro",
							"aria-label": "Custom distro",
							modelValue: hi.value,
							"onUpdate:modelValue": a[10] ||= (e) => hi.value = e,
							class: "w-40 font-mono",
							placeholder: "e.g. archlinux"
						}, null, 8, ["modelValue"])) : C("", !0)]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[82] ||= [T(" The curated list is verified against distrobuilder's own real image definitions — pick \"Other\" for anything else it supports; distrobuilder covers more than this list captures. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "builder-release" }, {
							default: h(() => [...a[83] ||= [T("Release", -1)]]),
							_: 1
						}),
						j("div", td, [_(v(no), {
							id: "builder-release",
							modelValue: q.value,
							"onUpdate:modelValue": a[11] ||= (e) => q.value = e,
							class: "w-48"
						}, {
							default: h(() => [(m(!0), p(D, null, A(ra.value, (e) => (m(), p("option", {
								key: e.value,
								value: e.value
							}, w(e.label), 9, nd))), 128)), j("option", { value: _1 }, "Other… (custom)")]),
							_: 1
						}, 8, ["modelValue"]), ea.value ? (m(), S(v(Z), {
							key: 0,
							id: "builder-custom-release",
							"aria-label": "Custom release",
							modelValue: gi.value,
							"onUpdate:modelValue": a[12] ||= (e) => gi.value = e,
							class: "w-40 font-mono",
							placeholder: "e.g. rolling"
						}, null, 8, ["modelValue"])) : C("", !0)]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[84] ||= [T("Options change with the distro above — a custom distro always shows the free-text field here too.", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "builder-alias" }, {
							default: h(() => [...a[85] ||= [T("Alias", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "builder-alias",
							modelValue: aa.value,
							"onUpdate:modelValue": a[13] ||= (e) => aa.value = e,
							class: "w-96 justify-self-end",
							placeholder: "my-custom-image"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[86] ||= [T(" Becomes the image's name in Incus once the build succeeds — other containers (and \"build variant\") reference it by this alias, so it must be unique. Not required to match the container's own name. ", -1)]]),
							_: 1
						})
					]),
					j("div", rd, [
						a[92] ||= j("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Packages & tools", -1),
						_(v(Q), {
							for: "package-search",
							class: "sr-only"
						}, {
							default: h(() => [...a[87] ||= [T("Search packages and tools", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "package-search",
							modelValue: fa.value,
							"onUpdate:modelValue": a[14] ||= (e) => fa.value = e,
							class: "w-full font-mono",
							placeholder: "Search apt, npm, PyPI, Homebrew…"
						}, null, 8, ["modelValue"]),
						_(v($), null, {
							default: h(() => [...a[88] ||= [T(" apt only searches when Debian or Ubuntu is selected above. npm and PyPI results aren't OS packages — adding one adds a setup command that runs after packages install, and auto-adds the Node.js or Python packages it needs. Homebrew results show for browsing but can't be added yet — there's no way to bootstrap Homebrew itself inside an image build. ", -1)]]),
							_: 1
						}),
						ga.value ? (m(), p("p", id, w(ga.value), 1)) : C("", !0),
						ma.value.length > 0 ? (m(), p("p", ad, [a[89] ||= T(" Some sources are unavailable right now, showing results from the rest: ", -1), (m(!0), p(D, null, A(ma.value, (e, t) => (m(), p("span", { key: e.ecosystem }, [T(w(t > 0 ? ", " : " "), 1), j("strong", null, w(to[e.ecosystem]), 1)]))), 128))])) : C("", !0),
						ha.value ? (m(), p("p", od, "Searching…")) : pa.value.length > 0 ? (m(), p("div", sd, [(m(!0), p(D, null, A(pa.value, (e) => (m(), p("div", {
							key: `${e.ecosystem}:${e.name}`,
							class: "flex items-center gap-2 rounded-md border border-border px-2.5 py-1.5 text-xs"
						}, [
							j("span", { class: O(["shrink-0 rounded px-1.5 py-0.5 font-mono text-[10px] font-semibold uppercase", e.ecosystem === "apt" ? "bg-primary/10 text-primary" : "bg-muted text-muted-foreground"]) }, w(to[e.ecosystem]), 3),
							j("div", cd, [
								j("span", ld, w(e.name), 1),
								e.version ? (m(), p("span", ud, w(e.version), 1)) : C("", !0),
								e.description ? (m(), p("p", dd, w(e.description), 1)) : C("", !0)
							]),
							e.ecosystem === "brew" ? (m(), p("span", fd, "not build-time yet")) : (m(), S(v(k), {
								key: 0,
								size: "sm",
								variant: "outline",
								disabled: oo(e),
								onClick: (t) => function(e) {
									e.ecosystem === "apt" ? function(e) {
										Y.add(e.name);
									}(e) : e.ecosystem === "npm" ? function(e) {
										ao("nodejs"), X.set(`npm:${e.name}`, `npm install -g ${e.name}`);
									}(e) : e.ecosystem === "pypi" && function(e) {
										ao("python3"), X.set(`pypi:${e.name}`, `pip3 install ${e.name}`);
									}(e);
								}(e)
							}, {
								default: h(() => [T(w(oo(e) ? "Added" : "+ Add"), 1)]),
								_: 2
							}, 1032, ["disabled", "onClick"]))
						]))), 128))])) : fa.value.trim().length >= 2 ? (m(), p("p", pd, "No matches.")) : C("", !0),
						Y.size > 0 ? (m(), p("div", md, [a[90] ||= j("p", { class: "mb-1.5 block text-xs font-medium" }, "Added from apt search", -1), j("div", hd, [(m(!0), p(D, null, A(Y, (e) => (m(), p("span", {
							key: e,
							class: "flex items-center gap-1.5 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [T(w(e) + " ", 1), j("button", {
							type: "button",
							"aria-label": `Remove apt package ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								Y.delete(e);
							}(e)
						}, "✕", 8, gd)]))), 128))])])) : C("", !0),
						X.size > 0 ? (m(), p("div", _d, [a[91] ||= j("p", { class: "mb-1.5 block text-xs font-medium" }, "Extra setup commands (run after packages install)", -1), j("div", ef, [(m(!0), p(D, null, A(X, ([e, t]) => (m(), p("div", {
							key: e,
							class: "flex items-center gap-2 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [j("span", tf, w(t), 1), j("button", {
							type: "button",
							"aria-label": `Remove setup command ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								X.delete(e);
							}(e)
						}, "✕", 8, nf)]))), 128))])])) : C("", !0)
					]),
					j("div", rf, [
						_(v(Q), {
							for: "builder-extra-packages",
							class: "mb-1.5 block text-xs text-muted-foreground"
						}, {
							default: h(() => [...a[93] ||= [T("Anything else? (one per line, or comma-separated)", -1)]]),
							_: 1
						}),
						o(j("textarea", {
							id: "builder-extra-packages",
							"onUpdate:modelValue": a[15] ||= (e) => ia.value = e,
							rows: "2",
							class: "border-input bg-background w-full rounded-md border px-3 py-2 text-sm font-mono",
							placeholder: "e.g. htop"
						}, null, 512), [[lr, ia.value]]),
						_(v($), null, {
							default: h(() => [...a[94] ||= [T(" Exact OS package names for the selected distro's package manager — merged with anything added from search above, duplicates removed. Use this for anything search didn't turn up. ", -1)]]),
							_: 1
						})
					]),
					j("div", af, [_(v(k), {
						disabled: oa.value,
						onClick: oy
					}, {
						default: h(() => [T(w(oa.value ? "Starting…" : "Build"), 1)]),
						_: 1
					}, 8, ["disabled"])])
				])])]),
				a[100] ||= j("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Results", -1),
				j("div", of, [
					a[99] ||= j("h3", { class: "mb-4 text-base font-semibold" }, "Builds", -1),
					_(v($), null, {
						default: h(() => [...a[97] ||= [T(" Live distrobuilder log output, streamed while a build runs. This list is client-side only and resets on page reload — successful builds still land in Saved images above, but the log history itself isn't persisted. ", -1)]]),
						_: 1
					}),
					ca.value.length === 0 ? (m(), p("div", sf, [...a[98] ||= [j("span", { class: "h-1.5 w-1.5 shrink-0 rounded-full bg-neutral-700" }, null, -1), j("span", { class: "font-mono text-[11px] text-neutral-500" }, [T(" Pick a distro and release above, then hit Build — progress and logs stream in here."), j("span", { class: "motion-safe:animate-pulse" }, "_")], -1)]])) : (m(), p("div", cf, [(m(!0), p(D, null, A(ca.value, (e) => (m(), p("div", {
						key: e.buildId,
						class: "rounded-md border border-border p-3"
					}, [
						j("div", lf, [j("div", uf, [j("span", df, w(e.alias), 1), j("span", ff, w(e.distro) + " / " + w(e.release), 1)]), _(v(rt), { variant: function(e) {
							switch (e) {
								case "success": return "green";
								case "failed": return "red";
								case "running": return "orange";
								default: return "gray";
							}
						}(e.status?.status) }, {
							default: h(() => [T(w(e.status?.status ?? "queued"), 1)]),
							_: 2
						}, 1032, ["variant"])]),
						e.status?.error || e.error ? (m(), p("div", pf, w(e.status?.error || e.error), 1)) : C("", !0),
						j("div", mf, [j("span", { class: O(["h-1.5 w-1.5 shrink-0 rounded-full", {
							"bg-emerald-500": e.status?.status === "success",
							"bg-red-500": e.status?.status === "failed",
							"bg-amber-500": e.status?.status === "running" || !e.status
						}]) }, null, 2), j("span", hf, "distrobuilder · " + w(e.buildId.slice(0, 8)), 1)]),
						j("pre", gf, w(e.status?.logTail || "Waiting for log output…"), 1)
					]))), 128))]))
				])
			])) : n.value === "jails" ? (m(), p("section", _f, [
				a[153] ||= j("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Dashboard", -1),
				j("div", ep, [
					j("div", tp, [a[101] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Total Containers", -1), j("p", np, w(M.value.length), 1)]),
					j("div", rp, [a[102] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Running", -1), j("p", ip, w(v(se).length), 1)]),
					j("div", ap, [a[103] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Stopped", -1), j("p", op, w(v(ce)), 1)]),
					j("div", sp, [a[104] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Daemon", -1), j("div", cp, [_(v(rt), { variant: d.value ? "orange" : c.value ? "green" : "red" }, {
						default: h(() => [T(w(d.value ? "Degraded" : c.value ? "Reachable" : "Not running"), 1)]),
						_: 1
					}, 8, ["variant"])])]),
					j("div", lp, [a[105] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Memory In Use", -1), j("p", up, w(v(he)(v(le))), 1)]),
					j("div", dp, [
						a[106] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Total CPU (live)", -1),
						j("p", fp, w(v(ot)()), 1),
						v(fe).length >= 2 ? (m(), p("svg", pp, [j("polyline", {
							points: v(st)(v(fe), "cpuPct"),
							fill: "none",
							stroke: "currentColor",
							"stroke-width": "1.5"
						}, null, 8, mp)])) : C("", !0),
						a[107] ||= j("p", { class: "mt-0.5 text-[10px] text-muted-foreground" }, "last ~2 min, sum of running containers", -1)
					])
				]),
				_(v($), { class: "mb-6" }, {
					default: h(() => [...a[108] ||= [T(" CPU shown here is a live rate (% of one core), computed from the change in cumulative CPU time between polls every 5 seconds — not the raw counter Incus reports, which only ever goes up. The sparkline is a rolling client-side window that resets on page reload; nothing is persisted server-side. ", -1)]]),
					_: 1
				}),
				j("div", hp, [j("div", gp, [
					a[114] ||= j("h3", { class: "mb-1 text-base font-semibold" }, "Network & ACL", -1),
					a[115] ||= j("p", { class: "mb-3 text-xs text-muted-foreground" }, " The policy currently configured for every container on this bridge (from saved config, not a live probe). ", -1),
					j("div", _p, [
						j("div", null, [a[109] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Bridge", -1), j("p", em, w(x.jailBridge || "—"), 1)]),
						j("div", null, [a[110] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Subnet", -1), j("p", tm, w(x.jailSubnet || "—"), 1)]),
						j("div", null, [a[111] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "ACL Name", -1), j("p", nm, w(x.aclName || "—"), 1)]),
						j("div", null, [a[112] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Blocked Ranges", -1), j("p", rm, w(cr(x.aclBlock).length) + " blocked", 1)]),
						j("div", null, [a[113] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Default Egress / Ingress", -1), j("p", im, w(x.aclDefaultEgress) + " / " + w(x.aclDefaultIngress), 1)])
					])
				]), j("div", am, [
					a[121] ||= j("h3", { class: "mb-1 text-base font-semibold" }, "Launch Container", -1),
					a[122] ||= j("p", { class: "mb-3 text-xs text-muted-foreground" }, " Applies the Container Defaults profile — no build step. Each container gets its own independent root filesystem and workspace even when launched from the same image. ", -1),
					j("div", om, [
						j("div", sm, [_(v(Q), {
							for: "new-container-name",
							class: "mb-2 block"
						}, {
							default: h(() => [...a[116] ||= [T("Container name", -1)]]),
							_: 1
						}), _(v(Z), {
							id: "new-container-name",
							modelValue: g.value,
							"onUpdate:modelValue": a[16] ||= (e) => g.value = e,
							placeholder: "new-container-name",
							class: "w-full font-mono"
						}, null, 8, ["modelValue"])]),
						j("div", cm, [_(v(Q), {
							for: "launch-image",
							class: "mb-2 block"
						}, {
							default: h(() => [...a[117] ||= [T("Image", -1)]]),
							_: 1
						}), _(v(no), {
							id: "launch-image",
							modelValue: ae.value,
							"onUpdate:modelValue": a[17] ||= (e) => ae.value = e,
							class: "w-full"
						}, {
							default: h(() => [j("option", lm, "Default (" + w(x.jailImage || "—") + ")", 1), (m(!0), p(D, null, A(fv.value, (e) => (m(), p("option", {
								key: e.alias,
								value: e.alias
							}, w(e.alias) + w(e.isMaster ? " (golden master)" : "") + " — " + w(e.distro) + "/" + w(e.release), 9, um))), 128))]),
							_: 1
						}, 8, ["modelValue"])]),
						_(v(k), {
							size: "sm",
							variant: "secondary",
							disabled: !!te.value,
							onClick: I
						}, {
							default: h(() => [...a[118] ||= [T("Launch", -1)]]),
							_: 1
						}, 8, ["disabled"])
					]),
					g.value && te.value ? (m(), p("p", dm, w(te.value), 1)) : C("", !0),
					j("div", fm, [_(v(_a), {
						id: "launch-allow-sudo",
						modelValue: P.value,
						"onUpdate:modelValue": a[18] ||= (e) => P.value = e
					}, null, 8, ["modelValue"]), a[119] ||= j("label", {
						for: "launch-allow-sudo",
						class: "cursor-pointer text-xs"
					}, " Allow sudo (NOPASSWD) for the agent user ", -1)]),
					_(v($), null, {
						default: h(() => [...a[120] ||= [T(" \"Default\" launches from Config → Container Defaults' image (the golden master, if one is set). Picking a specific image here launches from that image instead, just for this container — it doesn't change the default. Every launch, from any image, gets its own independent root filesystem; nothing is shared between containers built from the same source image. Sudo is off by default on purpose — the agent user having no path to root is what keeps a compromised dependency from escalating inside the container. Turning it on trades that away for convenience; you can also grant or check it later, per-container, from its Details panel. ", -1)]]),
						_: 1
					})
				])]),
				j("div", pm, [
					j("div", mm, [a[123] ||= j("h3", { class: "text-base font-semibold" }, "Containers", -1), v(ce) > 0 ? (m(), S(v(k), {
						key: 0,
						size: "sm",
						variant: "outline",
						disabled: _t.value,
						onClick: en
					}, {
						default: h(() => [T(w(_t.value ? "Deleting…" : `Delete ${v(ce)} stopped`), 1)]),
						_: 1
					}, 8, ["disabled"])) : C("", !0)]),
					_(v($), null, {
						default: h(() => [...a[124] ||= [T(" \"On bridge\" means this container's address falls inside the configured subnet — a real check, not a claim that the LAN-ban ACL is actively enforced for it specifically (that's a daemon-level policy on the whole bridge, shown above under Network & ACL). Each row's mini charts are the same rolling client-side window as the summary cards above. ", -1)]]),
						_: 1
					}),
					M.value.length === 0 ? (m(), p("p", hm, " No containers yet — launch one above to get started. ")) : (m(), p(D, { key: 1 }, [j("p", gm, " Total: " + w(v(se).length) + " container" + w(v(se).length === 1 ? "" : "s") + " running, " + w(v(he)(v(le))) + " memory, CPU time " + w(v(me)(Number(v(ue)))), 1), j("div", _m, [(m(!0), p(D, null, A(M.value, (e) => {
						var t;
						return m(), p("div", {
							key: e.name,
							class: O(["rounded-lg border border-border p-3", v(R) === e.name ? "border-primary/50" : "border-border"])
						}, [
							j("div", eh, [j("div", th, [
								j("span", nh, w(e.name), 1),
								e.ipv4 && x.jailSubnet && e.status.toLowerCase() === "running" && function(e, t) {
									let [n, r] = t.split("/");
									if (!n || r === void 0) return !1;
									let i = Number(r);
									if (!Number.isInteger(i) || i < 0 || i > 32) return !1;
									let a = ci(e), o = ci(n);
									if (a === null || o === null) return !1;
									if (i === 0) return !0;
									let s = 0xffffffff << 32 - i >>> 0;
									return (a & s) === (o & s);
								}(e.ipv4, x.jailSubnet) ? (m(), p("span", rh, "on bridge")) : C("", !0),
								_(v(rt), { variant: function(e) {
									let t = e.toLowerCase();
									return t === "running" ? "green" : t === "stopped" ? "gray" : "orange";
								}(e.status) }, {
									default: h(() => [T(w(e.status), 1)]),
									_: 2
								}, 1032, ["variant"])
							]), j("span", ih, w(e.ipv4 || "—"), 1)]),
							j("div", ah, [j("div", null, [j("p", {
								class: "text-[10px] font-semibold tracking-[0.06em] uppercase text-muted-foreground",
								title: `Live rate, % ${v(it)()}`
							}, "CPU", 8, oh), j("div", sh, [
								j("div", ch, [v(nt)(e) === null ? C("", !0) : (m(), p("div", {
									key: 0,
									class: "h-full rounded-full bg-primary",
									style: de({ width: v(nt)(e) + "%" })
								}, null, 4))]),
								j("span", lh, w(v(tt)(e)), 1),
								v(at)(e.name).length >= 2 ? (m(), p("svg", uh, [j("polyline", {
									points: v(st)(v(at)(e.name), "cpuPct"),
									fill: "none",
									stroke: "currentColor",
									"stroke-width": "1.5"
								}, null, 8, dh)])) : C("", !0)
							])]), j("div", null, [
								a[125] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.06em] uppercase text-muted-foreground" }, "Memory", -1),
								j("div", fh, [j("span", ph, w(v(ge)(e)), 1), v(at)(e.name).length >= 2 ? (m(), p("svg", mh, [j("polyline", {
									points: v(st)(v(at)(e.name), "memPct"),
									fill: "none",
									stroke: "currentColor",
									"stroke-width": "1.5"
								}, null, 8, hh)])) : C("", !0)]),
								v(_e)(e) === null ? C("", !0) : (m(), p("div", gh, [j("div", {
									class: "h-full rounded-full bg-primary",
									style: de({ width: v(_e)(e) + "%" })
								}, null, 4)]))
							])]),
							j("div", _h, [
								_(v(k), {
									size: "sm",
									variant: "outline",
									onClick: (t) => ht(e.name, "start")
								}, {
									default: h(() => [...a[126] ||= [T("Start", -1)]]),
									_: 1
								}, 8, ["onClick"]),
								_(v(k), {
									size: "sm",
									variant: "outline",
									onClick: (t) => ht(e.name, "stop")
								}, {
									default: h(() => [...a[127] ||= [T("Stop", -1)]]),
									_: 1
								}, 8, ["onClick"]),
								_(v(k), {
									size: "sm",
									variant: "secondary",
									disabled: e.status.toLowerCase() !== "running",
									onClick: (t) => oe.value = e.name
								}, {
									default: h(() => [...a[128] ||= [T("Console", -1)]]),
									_: 1
								}, 8, ["disabled", "onClick"]),
								_(v(k), {
									size: "sm",
									variant: "outline",
									onClick: (t) => v(on)(e.name)
								}, {
									default: h(() => [T(w(v(R) === e.name ? "Hide manage" : "Manage"), 1)]),
									_: 2
								}, 1032, ["onClick"]),
								_(v(k), {
									size: "sm",
									variant: "destructive",
									onClick: (t) => gt(e.name)
								}, {
									default: h(() => [...a[129] ||= [T("Delete", -1)]]),
									_: 1
								}, 8, ["onClick"])
							]),
							v(R) === e.name ? (m(), p("div", eg, [v(tn) ? (m(), p("p", tg, "Loading…")) : v(F) ? (m(), p(D, { key: 1 }, [
								j("div", ng, [
									j("div", null, [a[130] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Image", -1), j("p", rg, w(v(F).imageOs || "—") + " " + w(v(F).imageRelease || ""), 1)]),
									j("div", null, [a[131] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Profiles", -1), j("p", ig, w(v(F).profiles.join(", ")), 1)]),
									j("div", null, [a[132] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Storage pool", -1), j("p", ag, w(v(F).storagePool || "—"), 1)]),
									j("div", null, [a[133] ||= j("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Bridge", -1), j("p", og, w(v(F).networkBridge || "—"), 1)])
								]),
								j("div", sg, [j("div", cg, [
									j("div", null, [_(v(Q), {
										for: "detail-cpu-limit",
										class: "mb-1 flex items-center gap-1.5 text-xs"
									}, {
										default: h(() => [a[135] ||= T(" CPU limit ", -1), v(F).cpuLimitIsOverride ? (m(), S(v(rt), {
											key: 0,
											variant: "orange"
										}, {
											default: h(() => [...a[134] ||= [T("override", -1)]]),
											_: 1
										})) : C("", !0)]),
										_: 1
									}), j("div", lg, [_(v(Z), {
										id: "detail-cpu-limit",
										modelValue: v(nn),
										"onUpdate:modelValue": a[19] ||= (e) => l(nn) ? nn.value = e : null,
										class: "w-24 font-mono",
										placeholder: "e.g. 2"
									}, null, 8, ["modelValue"]), _(v(k), {
										size: "sm",
										variant: "outline",
										disabled: L.value,
										onClick: cn
									}, {
										default: h(() => [...a[136] ||= [T("Apply", -1)]]),
										_: 1
									}, 8, ["disabled"])])]),
									j("div", null, [_(v(Q), {
										for: "detail-memory-limit",
										class: "mb-1 flex items-center gap-1.5 text-xs"
									}, {
										default: h(() => [a[138] ||= T(" Memory limit ", -1), v(F).memoryLimitIsOverride ? (m(), S(v(rt), {
											key: 0,
											variant: "orange"
										}, {
											default: h(() => [...a[137] ||= [T("override", -1)]]),
											_: 1
										})) : C("", !0)]),
										_: 1
									}), j("div", ug, [_(v(Z), {
										id: "detail-memory-limit",
										modelValue: v(rn),
										"onUpdate:modelValue": a[20] ||= (e) => l(rn) ? rn.value = e : null,
										class: "w-24 font-mono",
										placeholder: "e.g. 4GiB"
									}, null, 8, ["modelValue"]), _(v(k), {
										size: "sm",
										variant: "outline",
										disabled: L.value,
										onClick: ln
									}, {
										default: h(() => [...a[139] ||= [T("Apply", -1)]]),
										_: 1
									}, 8, ["disabled"])])]),
									v(F).cpuLimitIsOverride || v(F).memoryLimitIsOverride ? (m(), S(v(k), {
										key: 0,
										size: "sm",
										variant: "outline",
										disabled: L.value,
										onClick: un
									}, {
										default: h(() => [...a[140] ||= [T("Use profile default", -1)]]),
										_: 1
									}, 8, ["disabled"])) : C("", !0)
								]), j("div", null, [_(v(Q), {
									for: "detail-workspace",
									class: "mb-1 flex items-center gap-1.5 text-xs"
								}, {
									default: h(() => [a[142] ||= T(" Workspace host path (/workspace) ", -1), v(F).workspaceIsOverride ? (m(), S(v(rt), {
										key: 0,
										variant: "orange"
									}, {
										default: h(() => [...a[141] ||= [T("override", -1)]]),
										_: 1
									})) : C("", !0)]),
									_: 1
								}), j("div", dg, [
									_(v(Z), {
										id: "detail-workspace",
										modelValue: v(an),
										"onUpdate:modelValue": a[21] ||= (e) => l(an) ? an.value = e : null,
										class: "flex-1 font-mono"
									}, null, 8, ["modelValue"]),
									_(v(k), {
										size: "sm",
										variant: "outline",
										disabled: L.value,
										onClick: dn
									}, {
										default: h(() => [...a[143] ||= [T("Apply", -1)]]),
										_: 1
									}, 8, ["disabled"]),
									v(F).workspaceIsOverride ? (m(), S(v(k), {
										key: 0,
										size: "sm",
										variant: "outline",
										disabled: L.value,
										onClick: fn
									}, {
										default: h(() => [...a[144] ||= [T("Use profile default", -1)]]),
										_: 1
									}, 8, ["disabled"])) : C("", !0)
								])])]),
								!(t = v(F)).workspaceIsOverride && t.workspaceHostPath?.endsWith("/default-workspace") ? (m(), p("div", fg, [a[145] ||= j("span", null, [
									T(" This container shares "),
									j("span", { class: "font-mono" }, "/workspace"),
									T(" with every other container still on the profile's default — file writes are live-visible between them. ")
								], -1), _(v(k), {
									size: "sm",
									variant: "outline",
									disabled: V.value,
									onClick: pn
								}, {
									default: h(() => [T(w(V.value ? "Isolating…" : "Isolate this container's workspace"), 1)]),
									_: 1
								}, 8, ["disabled"])])) : C("", !0),
								v(B) ? (m(), p("p", pg, w(v(B)), 1)) : C("", !0),
								_(v($), null, {
									default: h(() => [...a[146] ||= [T(" Values without an \"override\" badge are inherited straight from the container's profile and apply to every container using it. Applying here overrides just this one instance — it won't touch the profile or any other container. Memory limit changes need a restart of this container to actually take effect on a running instance (verified: clearing an override alone doesn't shrink an already-larger live cgroup limit back down). Isolating a shared workspace points it at a new, empty per-container directory — it does not copy any files already sitting in the old shared one. ", -1)]]),
									_: 1
								}),
								j("div", mg, [
									j("p", hg, [a[147] ||= T(" Sudo (agent user) ", -1), _(v(rt), { variant: v(F).sudoEnabled ? "green" : "gray" }, {
										default: h(() => [T(w(v(F).sudoEnabled ? "enabled" : "disabled"), 1)]),
										_: 1
									}, 8, ["variant"])]),
									v(F).sudoEnabled ? C("", !0) : (m(), S(v(k), {
										key: 0,
										size: "sm",
										variant: "outline",
										disabled: rr.value,
										onClick: ir
									}, {
										default: h(() => [T(w(rr.value ? "Granting…" : "Grant sudo (NOPASSWD)"), 1)]),
										_: 1
									}, 8, ["disabled"])),
									_(v($), null, {
										default: h(() => [...a[148] ||= [
											T(" Off by default on purpose — this is what keeps a compromised dependency from escalating to root inside the container. Granting sudo here applies immediately to the running container and can't be un-granted from this panel (remove ", -1),
											j("span", { class: "font-mono" }, "/etc/sudoers.d/agent", -1),
											T(" manually, or via the privileged command box below, if you need to revoke it). ", -1)
										]]),
										_: 1
									})
								]),
								j("div", gg, [
									_(v(Q), {
										for: "homebrew-formula",
										class: "mb-1 block text-xs"
									}, {
										default: h(() => [...a[149] ||= [T("Install a package (Homebrew)", -1)]]),
										_: 1
									}),
									j("div", _g, [_(v(Z), {
										id: "homebrew-formula",
										modelValue: mn.value,
										"onUpdate:modelValue": a[22] ||= (e) => mn.value = e,
										class: "w-48 font-mono",
										placeholder: "e.g. wget",
										onKeydown: ai(ri(nr, ["prevent"]), ["enter"])
									}, null, 8, ["modelValue", "onKeydown"]), _(v(k), {
										size: "sm",
										variant: "outline",
										disabled: !mn.value.trim() || hn.value,
										onClick: nr
									}, {
										default: h(() => [T(w(hn.value ? "Installing…" : "Install"), 1)]),
										_: 1
									}, 8, ["disabled"])]),
									gn.value ? (m(), p("p", e_, w(gn.value), 1)) : C("", !0),
									_n.value ? (m(), p("p", t_, w(_n.value), 1)) : C("", !0),
									_(v($), null, {
										default: h(() => [...a[150] ||= [
											T(" Best-effort: bootstraps Homebrew itself under this container's non-root \"agent\" user if it isn't already present (needs bash and git inside the container), installing to ", -1),
											j("span", { class: "font-mono" }, "~/.linuxbrew", -1),
											T(" rather than Homebrew's usual shared system path — the official installer needs ", -1),
											j("span", { class: "font-mono" }, "sudo", -1),
											T(" for that path, and \"agent\" deliberately has none inside these containers. This runs against the LIVE container over exec — it isn't baked into the image, so a rebuilt or replacement container won't have it. ", -1)
										]]),
										_: 1
									})
								]),
								j("div", n_, [
									_(v(Q), {
										for: "privileged-command",
										class: "mb-1 block text-xs"
									}, {
										default: h(() => [...a[151] ||= [T("Run a privileged command", -1)]]),
										_: 1
									}),
									j("div", r_, [_(v(Z), {
										id: "privileged-command",
										modelValue: ar.value,
										"onUpdate:modelValue": a[23] ||= (e) => ar.value = e,
										class: "flex-1 font-mono",
										placeholder: "e.g. apt-get install -y htop",
										onKeydown: ai(ri(sr, ["prevent"]), ["enter"])
									}, null, 8, ["modelValue", "onKeydown"]), _(v(k), {
										size: "sm",
										variant: "outline",
										disabled: !ar.value.trim() || U.value,
										onClick: sr
									}, {
										default: h(() => [T(w(U.value ? "Running…" : "Run"), 1)]),
										_: 1
									}, 8, ["disabled"])]),
									W.value ? (m(), p("div", i_, [j("p", { class: O(["text-xs", W.value.status === "success" ? "text-unraid-green-800" : "text-destructive"]) }, w(W.value.message), 3), W.value.stdout || W.value.stderr ? (m(), p("pre", a_, w([W.value.stdout, W.value.stderr].filter(Boolean).join("\n")), 1)) : C("", !0)])) : C("", !0),
									_(v($), null, {
										default: h(() => [...a[152] ||= [T(" Runs as root, mediated by you here in the UI — the container's own \"agent\" user never gets this capability, so this stays safe even with sudo left off. Good for one-off fixes (a forgotten package) without needing the sudo toggle at all. ", -1)]]),
										_: 1
									})
								])
							], 64)) : C("", !0)])) : C("", !0)
						], 2);
					}), 128))])], 64))
				])
			])) : n.value === "config" ? (m(), p("section", o_, [j("div", s_, [
				j("section", c_, [
					a[168] ||= j("p", { class: "mb-1 text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Runtime", -1),
					a[169] ||= j("h3", { class: "mb-4 text-base font-semibold" }, "Service", -1),
					j("div", l_, [
						_(v(Q), { for: "config-enabled" }, {
							default: h(() => [...a[154] ||= [T("Enable Incus", -1)]]),
							_: 1
						}),
						_(v(_a), {
							id: "config-enabled",
							modelValue: x.enabled,
							"onUpdate:modelValue": a[24] ||= (e) => x.enabled = e
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[155] ||= [
								T(" Starts incusd on array start. Leaving this off keeps the daemon — and its private-prefixed binaries under ", -1),
								j("span", { class: "font-mono" }, "/usr/local/incus/", -1),
								T(" — installed but never running. ", -1)
							]]),
							_: 1
						}),
						_(v(Q), { for: "config-dashboard-widget" }, {
							default: h(() => [...a[156] ||= [T("Show Dashboard widget", -1)]]),
							_: 1
						}),
						_(v(_a), {
							id: "config-dashboard-widget",
							modelValue: x.dashboardWidgetEnable,
							"onUpdate:modelValue": a[25] ||= (e) => x.dashboardWidgetEnable = e
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[157] ||= [T(" Shows a jail-status box (running/stopped/other counts) on Unraid's Main/Dashboard tab. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "config-state-dir" }, {
							default: h(() => [...a[158] ||= [T("Incus state directory", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-state-dir",
							modelValue: x.stateDir,
							"onUpdate:modelValue": a[26] ||= (e) => x.stateDir = e,
							class: "w-96 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[159] ||= [T(" Where incusd keeps its database, storage pool, and container state. Must be real persistent storage on the array, not tmpfs — this is the one thing that survives a reboot or plugin update. ", -1)]]),
							_: 1
						})
					]),
					j("div", u_, [a[167] ||= j("h4", { class: "mb-3 text-sm font-semibold" }, "Storage pool", -1), j("div", d_, [
						_(v(Q), { for: "config-storage-driver" }, {
							default: h(() => [...a[160] ||= [T("Storage driver", -1)]]),
							_: 1
						}),
						_(v(no), {
							id: "config-storage-driver",
							modelValue: x.storageDriver,
							"onUpdate:modelValue": a[27] ||= (e) => x.storageDriver = e,
							class: "w-56 justify-self-end"
						}, {
							default: h(() => [...a[161] ||= [j("option", { value: "dir" }, "dir (simple, no pool required)", -1), j("option", { value: "zfs" }, "zfs (snapshots/speed, needs existing pool)", -1)]]),
							_: 1
						}, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[162] ||= [
								j("span", { class: "font-mono" }, "dir", -1),
								T(" needs no existing pool and always works — it's the default for exactly that reason. ", -1),
								j("span", { class: "font-mono" }, "zfs", -1),
								T(" gets snapshots and speed, but the pool or dataset must already exist on your system; there's no safe way to auto-create one on your array. ", -1)
							]]),
							_: 1
						}),
						ct.value ? (m(), p(D, { key: 0 }, [
							_(v(Q), { for: "config-storage-source" }, {
								default: h(() => [...a[163] ||= [T("ZFS pool/dataset", -1)]]),
								_: 1
							}),
							_(v(Z), {
								id: "config-storage-source",
								modelValue: x.storageSource,
								"onUpdate:modelValue": a[28] ||= (e) => x.storageSource = e,
								class: "w-96 justify-self-end font-mono"
							}, null, 8, ["modelValue"]),
							_(v($), { class: "col-span-2" }, {
								default: h(() => [...a[164] ||= [
									T(" An existing pool or dataset path, e.g. ", -1),
									j("span", { class: "font-mono" }, "nvme/incus", -1),
									T(". A dataset under this path is created if missing, but the pool itself must already exist. ", -1)
								]]),
								_: 1
							})
						], 64)) : C("", !0),
						_(v(Q), { for: "config-storage-pool" }, {
							default: h(() => [...a[165] ||= [T("Incus storage pool name", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-storage-pool",
							modelValue: x.storagePoolName,
							"onUpdate:modelValue": a[29] ||= (e) => x.storagePoolName = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[166] ||= [T(" The name Incus itself uses for this storage pool internally — cosmetic, doesn't need to match anything else on the host. ", -1)]]),
							_: 1
						})
					])])
				]),
				j("section", f_, [
					a[195] ||= j("p", { class: "mb-1 text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Network & Access", -1),
					a[196] ||= j("h3", { class: "mb-4 text-base font-semibold" }, "Network & ACL (LAN-ban)", -1),
					a[197] ||= j("p", { class: "mb-4 text-xs text-muted-foreground" }, " Controls the bridge/subnet containers attach to and the firewall rules governing what they can reach. ", -1),
					j("div", p_, [
						_(v(Q), { for: "config-bridge" }, {
							default: h(() => [...a[170] ||= [T("Container bridge", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-bridge",
							modelValue: x.jailBridge,
							"onUpdate:modelValue": a[30] ||= (e) => x.jailBridge = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[171] ||= [T(" A dedicated NAT bridge name for containers, kept separate from Unraid's own br0 so container traffic never touches host networking directly. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "config-subnet" }, {
							default: h(() => [...a[172] ||= [T("Container subnet", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-subnet",
							modelValue: x.jailSubnet,
							"onUpdate:modelValue": a[31] ||= (e) => x.jailSubnet = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[173] ||= [T(" CIDR for the bridge. Defaults to an RFC 2544 benchmark range specifically because it won't collide with a typical home or office LAN. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "config-nat" }, {
							default: h(() => [...a[174] ||= [T("NAT", -1)]]),
							_: 1
						}),
						_(v(_a), {
							id: "config-nat",
							modelValue: x.jailNat,
							"onUpdate:modelValue": a[32] ||= (e) => x.jailNat = e
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[175] ||= [T(" Routes container traffic to the Internet through the host. Turning this off isolates containers with no outbound access at all — no Internet, no LAN. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "config-ipv6" }, {
							default: h(() => [...a[176] ||= [T("IPv6", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-ipv6",
							"model-value": "none",
							disabled: "",
							readonly: "",
							"aria-describedby": "config-ipv6-policy",
							class: "w-48 justify-self-end font-mono"
						}),
						_(v($), {
							id: "config-ipv6-policy",
							class: "col-span-2"
						}, {
							default: h(() => [...a[177] ||= [
								T(" Fixed to ", -1),
								j("span", { class: "font-mono" }, "none", -1),
								T(": IPv6 is deliberately fail-closed until the plugin can enforce isolation equivalent to the IPv4 ACL policy. Containers cannot enable it from this page. ", -1)
							]]),
							_: 1
						}),
						_(v(Q), { for: "config-acl-name" }, {
							default: h(() => [...a[178] ||= [T("ACL name", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-acl-name",
							modelValue: x.aclName,
							"onUpdate:modelValue": a[33] ||= (e) => x.aclName = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[179] ||= [T(" The name of the Incus network ACL that enforces the LAN ban — created and applied to the bridge by the array-start init script. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "config-egress" }, {
							default: h(() => [...a[180] ||= [T("Default egress action", -1)]]),
							_: 1
						}),
						_(v(no), {
							id: "config-egress",
							modelValue: x.aclDefaultEgress,
							"onUpdate:modelValue": a[34] ||= (e) => x.aclDefaultEgress = e,
							class: "w-32 justify-self-end"
						}, {
							default: h(() => [...a[181] ||= [j("option", { value: "allow" }, "allow", -1), j("option", { value: "drop" }, "drop", -1)]]),
							_: 1
						}, 8, ["modelValue"]),
						_(v(Q), { for: "config-ingress" }, {
							default: h(() => [...a[182] ||= [T("Default ingress action", -1)]]),
							_: 1
						}),
						_(v(no), {
							id: "config-ingress",
							modelValue: x.aclDefaultIngress,
							"onUpdate:modelValue": a[35] ||= (e) => x.aclDefaultIngress = e,
							class: "w-32 justify-self-end"
						}, {
							default: h(() => [...a[183] ||= [j("option", { value: "allow" }, "allow", -1), j("option", { value: "drop" }, "drop", -1)]]),
							_: 1
						}, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[184] ||= [T(" What happens to traffic not covered by a rule above. Egress defaults to allow (deny-list model — Internet stays reachable unless explicitly blocked); ingress defaults to drop (nothing reaches a container unsolicited). Tailscale's CGNAT range (100.64.0.0/10) is blocked by default; add only the narrow allow-hole a container genuinely needs rather than exposing the whole tailnet. ", -1)]]),
							_: 1
						})
					]),
					j("div", m_, [
						_(v(Q), {
							for: "new-blocked-cidr",
							class: "mb-1.5 block"
						}, {
							default: h(() => [...a[185] ||= [T("Blocked CIDRs (deny-list)", -1)]]),
							_: 1
						}),
						gr.value.length > 0 ? (m(), p("div", h_, [(m(!0), p(D, null, A(gr.value, (e) => (m(), p("span", {
							key: e,
							class: "flex items-center gap-1.5 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [T(w(e) + " ", 1), j("button", {
							type: "button",
							"aria-label": `Remove blocked CIDR ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								x.aclBlock = gr.value.filter((t) => t !== e).join(",");
							}(e)
						}, "✕", 8, g_)]))), 128))])) : C("", !0),
						j("div", __, [_(v(Z), {
							id: "new-blocked-cidr",
							modelValue: ei.value,
							"onUpdate:modelValue": a[36] ||= (e) => ei.value = e,
							class: "w-full font-mono",
							placeholder: "e.g. 10.0.0.0/8",
							onKeydown: ai(ri(oi, ["prevent"]), ["enter"])
						}, null, 8, ["modelValue", "onKeydown"]), _(v(k), {
							size: "sm",
							variant: "outline",
							disabled: !ei.value.trim(),
							onClick: oi
						}, {
							default: h(() => [...a[186] ||= [T("Add", -1)]]),
							_: 1
						}, 8, ["disabled"])]),
						ni.value ? (m(), p("p", e1, w(ni.value), 1)) : C("", !0),
						_(v($), null, {
							default: h(() => [...a[187] ||= [T(" Ranges containers may not reach — this is the actual LAN ban. Add one CIDR at a time; defaults to the private IPv4 ranges (RFC 1918) plus link-local addresses. ", -1)]]),
							_: 1
						})
					]),
					j("div", t1, [
						_(v(Q), {
							for: "new-allow-cidr",
							class: "mb-1.5 block"
						}, {
							default: h(() => [...a[188] ||= [T("Allow-holes (punched before block rules)", -1)]]),
							_: 1
						}),
						_r.value.length > 0 ? (m(), p("div", n1, [(m(!0), p(D, null, A(_r.value, (e) => (m(), p("span", {
							key: e,
							class: "flex items-center gap-1.5 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [T(w(e) + " ", 1), j("button", {
							type: "button",
							"aria-label": `Remove allowed CIDR ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								x.aclAllow = _r.value.filter((t) => t !== e).join(",");
							}(e)
						}, "✕", 8, r1)]))), 128))])) : C("", !0),
						j("div", i1, [_(v(Z), {
							id: "new-allow-cidr",
							modelValue: ti.value,
							"onUpdate:modelValue": a[37] ||= (e) => ti.value = e,
							class: "w-full font-mono",
							placeholder: "e.g. 100.64.0.0/10",
							onKeydown: ai(ri(si, ["prevent"]), ["enter"])
						}, null, 8, ["modelValue", "onKeydown"]), _(v(k), {
							size: "sm",
							variant: "outline",
							disabled: !ti.value.trim(),
							onClick: si
						}, {
							default: h(() => [...a[189] ||= [T("Add", -1)]]),
							_: 1
						}, 8, ["disabled"])]),
						ii.value ? (m(), p("p", a1, w(ii.value), 1)) : C("", !0),
						_(v($), null, {
							default: h(() => [...a[190] ||= [T(" Exceptions punched through the block list before it's evaluated — e.g. one specific internal service (a local LLM, a search index) a container legitimately needs to reach. ", -1)]]),
							_: 1
						})
					]),
					j("div", o1, [
						a[193] ||= j("h4", { class: "mb-3 text-sm font-semibold" }, "Tailscale", -1),
						a[194] ||= j("p", { class: "mb-4 text-xs text-muted-foreground" }, " Optional — when set, new containers automatically join your tailnet using this key. ", -1),
						j("div", s1, [
							_(v(Q), { for: "tailscale-auth-key" }, {
								default: h(() => [...a[191] ||= [T("Tailscale auth key", -1)]]),
								_: 1
							}),
							j("div", c1, [
								_(v(Z), {
									id: "tailscale-auth-key",
									modelValue: ut.value,
									"onUpdate:modelValue": a[38] ||= (e) => ut.value = e,
									type: lt.value ? "text" : "password",
									class: "w-72 font-mono",
									placeholder: x.tsAuthKeyConfigured ? "Configured — enter a replacement" : "tskey-auth-…"
								}, null, 8, [
									"modelValue",
									"type",
									"placeholder"
								]),
								_(v(k), {
									size: "sm",
									variant: "outline",
									onClick: a[39] ||= (e) => lt.value = !lt.value
								}, {
									default: h(() => [T(w(lt.value ? "Hide" : "Show"), 1)]),
									_: 1
								}),
								x.tsAuthKeyConfigured ? (m(), S(v(k), {
									key: 0,
									size: "sm",
									variant: "outline",
									onClick: a[40] ||= (e) => dt.value = !dt.value
								}, {
									default: h(() => [T(w(dt.value ? "Keep key" : "Clear on save"), 1)]),
									_: 1
								})) : C("", !0)
							]),
							_(v($), { class: "col-span-2" }, {
								default: h(() => [...a[192] ||= [T(" The stored key is write-only and is never returned to this page. A reusable or ephemeral key from your Tailscale admin console. Best-effort: if a container's image doesn't have Tailscale installed, joining is silently skipped rather than failing the launch — it never blocks a container from starting. ", -1)]]),
								_: 1
							})
						])
					])
				]),
				j("section", l1, [
					a[216] ||= j("p", { class: "mb-1 text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Container Defaults", -1),
					a[217] ||= j("h3", { class: "mb-4 text-base font-semibold" }, "Defaults", -1),
					j("div", u1, [
						_(v(Q), { for: "config-profile" }, {
							default: h(() => [...a[198] ||= [T("Container profile", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-profile",
							modelValue: x.jailProfile,
							"onUpdate:modelValue": a[41] ||= (e) => x.jailProfile = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[199] ||= [T(" The Incus profile new containers launch with — sets resource limits, network, and mounts, defined in the array-start init script's profile template. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "config-image" }, {
							default: h(() => [...a[200] ||= [T("Default image", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-image",
							modelValue: x.jailImage,
							"onUpdate:modelValue": a[42] ||= (e) => x.jailImage = e,
							class: "w-96 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[201] ||= [
								T(" Used when launching a container without picking a specific image — either a remote reference like ", -1),
								j("span", { class: "font-mono" }, "images:debian/trixie/cloud", -1),
								T(", or a locally-built image's alias. Marking an image as the golden master in the Builder tab sets this automatically. ", -1)
							]]),
							_: 1
						}),
						_(v(Q), { for: "config-nesting" }, {
							default: h(() => [...a[202] ||= [T("Allow nesting", -1)]]),
							_: 1
						}),
						_(v(_a), {
							id: "config-nesting",
							modelValue: x.jailNesting,
							"onUpdate:modelValue": a[43] ||= (e) => x.jailNesting = e
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[203] ||= [T(" Lets a container run Docker or Incus inside itself — needed for agents that spin up their own sandboxes, but widens what a compromised container could reach. ", -1)]]),
							_: 1
						}),
						_(v(Q), { for: "config-cpu" }, {
							default: h(() => [...a[204] ||= [T("CPU limit", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-cpu",
							modelValue: x.jailCpu,
							"onUpdate:modelValue": a[44] ||= (e) => x.jailCpu = e,
							class: "w-24 justify-self-end font-mono",
							placeholder: "empty = no cap"
						}, null, 8, ["modelValue"]),
						re.value ? (m(), p("p", d1, w(re.value), 1)) : C("", !0),
						_(v(Q), { for: "config-memory" }, {
							default: h(() => [...a[205] ||= [T("Memory limit", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-memory",
							modelValue: x.jailMemory,
							"onUpdate:modelValue": a[45] ||= (e) => x.jailMemory = e,
							class: "w-24 justify-self-end font-mono",
							placeholder: "empty = no cap"
						}, null, 8, ["modelValue"]),
						ie.value ? (m(), p("p", f1, w(ie.value), 1)) : C("", !0),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[206] ||= [
								T(" Hard resource ceiling applied via the container profile at launch — CPU as a core count (e.g. ", -1),
								j("span", { class: "font-mono" }, "2", -1),
								T("), memory with a unit (e.g. ", -1),
								j("span", { class: "font-mono" }, "4GiB", -1),
								T("). Leave either empty for no cap. ", -1)
							]]),
							_: 1
						}),
						_(v(Q), { for: "config-workspace" }, {
							default: h(() => [...a[207] ||= [T("Workspace root", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-workspace",
							modelValue: x.jailWorkspaceRoot,
							"onUpdate:modelValue": a[46] ||= (e) => x.jailWorkspaceRoot = e,
							class: "w-96 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[208] ||= [
								T(" Host directory holding per-container workspaces, bind-mounted in with idmap shifting. Must be real persistent storage — the init script refuses to start if it's tmpfs, since that would silently lose \"persistent\" data on every reboot. Prefer a real device mount (e.g. ", -1),
								j("span", { class: "font-mono" }, "/mnt/cache/appdata/...", -1),
								T(") over a ", -1),
								j("span", { class: "font-mono" }, "/mnt/user/...", -1),
								T(" path — Unraid's shfs FUSE union view generally doesn't support the idmapped-mount feature the shift needs. ", -1)
							]]),
							_: 1
						}),
						_(v(Q), { for: "config-agent-uid" }, {
							default: h(() => [...a[209] ||= [T("Agent UID", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-agent-uid",
							modelValue: x.jailAgentUid,
							"onUpdate:modelValue": a[47] ||= (e) => x.jailAgentUid = e,
							class: "w-24 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v(Q), { for: "config-agent-gid" }, {
							default: h(() => [...a[210] ||= [T("Agent GID", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-agent-gid",
							modelValue: x.jailAgentGid,
							"onUpdate:modelValue": a[48] ||= (e) => x.jailAgentGid = e,
							class: "w-24 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						_(v($), { class: "col-span-2" }, {
							default: h(() => [...a[211] ||= [T(" The uid/gid inside each container mapped to your host user — match your own host user if you want files under the bind-mounted workspace to show correct ownership from outside the container. ", -1)]]),
							_: 1
						})
					]),
					j("div", p1, [
						a[214] ||= j("h4", { class: "mb-3 text-sm font-semibold" }, "Bind mounts", -1),
						_(v(Q), {
							for: "config-bind-mounts",
							class: "mb-2 block"
						}, {
							default: h(() => [...a[212] ||= [T("Host config bind-mounts", -1)]]),
							_: 1
						}),
						_(v(Z), {
							id: "config-bind-mounts",
							modelValue: x.jailBindMounts,
							"onUpdate:modelValue": a[49] ||= (e) => x.jailBindMounts = e,
							class: "w-full font-mono",
							placeholder: "/boot/config/plugins/incus/bind-mounts/claude:/home/agent/.claude:ro"
						}, null, 8, ["modelValue"]),
						a[215] ||= j("p", { class: "mt-2 text-xs text-muted-foreground" }, " Comma-separated host:container[:ro|rw] triples from approved roots. Mounts default to read-only; only sources beneath the workspace root may be writable. ", -1),
						_(v($), null, {
							default: h(() => [...a[213] ||= [
								T(" Copy curated agent config under ", -1),
								j("span", { class: "font-mono" }, "/boot/config/plugins/incus/bind-mounts", -1),
								T(" rather than exposing host home or system paths. Sources must resolve beneath that directory or the configured workspace root; config-root mounts are always read-only. ", -1)
							]]),
							_: 1
						})
					])
				])
			]), j("div", m1, [_(v(k), {
				disabled: i.value || !!re.value || !!ie.value,
				onClick: mt
			}, {
				default: h(() => [T(w(i.value ? "Applying…" : "Apply"), 1)]),
				_: 1
			}, 8, ["disabled"])])])) : C("", !0)
		], 64)), oe.value ? (m(), S(v(t), {
			key: 2,
			"jail-name": oe.value,
			onClose: a[50] ||= (e) => oe.value = null
		}, null, 8, ["jail-name"])) : C("", !0)]));
	}
}), { shadowRoot: !1 });
customElements.get("incus-settings-app") || customElements.define("incus-settings-app", t0);
