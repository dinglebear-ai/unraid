import { $ as B, A as rr, B as la, C, D as i, E as a, F as o, G as s, H as c, I as l, J as u, K as d, L as f, M as p, N, O as h, P as ee, Q as te, R as ne, S as re, T as ie, U as ae, V as oe, W as se, X as ce, Y as g, Z as _, _ as v, a as le, at as ue, b as de, c as fe, ct as pe, d as I, dt as me, et as b, f as x, ft, g as S, gt as ge, h as _e, ht as et, i as tt, it as nt, j, k as w, l as T, lt as rt, m as it, mt as E, n as at, nt as ot, o as D, ot as st, p as O, pt as ct, q, r as A, rt as lt, s as ut, st as J, t as M, tt as m, u as P, ut as dt, v as he, w as pt, x as F, y, z as L } from "./incus-settings-graphql-client-BRuHthWO.js";
// node_modules/@vue/runtime-dom/dist/runtime-dom.esm-bundler.js
var mt = void 0, ht = typeof window < "u" && window.trustedTypes;
if (ht) try {
	mt = /* @__PURE__ */ ht.createPolicy("vue", { createHTML: (e) => e });
} catch {}
var gt = mt ? (e) => mt.createHTML(e) : (e) => e, _t = "http://www.w3.org/2000/svg", en = "http://www.w3.org/1998/Math/MathML", R = typeof document < "u" ? document : null, z = R && /* @__PURE__ */ R.createElement("template"), e = {
	insert: (e, t, n) => {
		t.insertBefore(e, n || null);
	},
	remove: (e) => {
		let t = e.parentNode;
		t && t.removeChild(e);
	},
	createElement: (e, t, n, r) => {
		let i = t === "svg" ? R.createElementNS(_t, e) : t === "mathml" ? R.createElementNS(en, e) : n ? R.createElement(e, { is: n }) : R.createElement(e);
		return e === "select" && r && r.multiple != null && i.setAttribute("multiple", r.multiple), i;
	},
	createText: (e) => R.createTextNode(e),
	createComment: (e) => R.createComment(e),
	setText: (e, t) => {
		e.nodeValue = t;
	},
	setElementText: (e, t) => {
		e.textContent = t;
	},
	parentNode: (e) => e.parentNode,
	nextSibling: (e) => e.nextSibling,
	querySelector: (e) => R.querySelector(e),
	setScopeId(e, t) {
		e.setAttribute(t, "");
	},
	insertStaticContent(e, t, n, r, i, a) {
		let o = n ? n.previousSibling : t.lastChild;
		if (i && (i === a || i.nextSibling)) for (; t.insertBefore(i.cloneNode(!0), n), i !== a && (i = i.nextSibling););
		else {
			z.innerHTML = gt(r === "svg" ? `<svg>${e}</svg>` : r === "mathml" ? `<math>${e}</math>` : e);
			let i = z.content;
			if (r === "svg" || r === "mathml") {
				let e = i.firstChild;
				for (; e.firstChild;) i.appendChild(e.firstChild);
				i.removeChild(e);
			}
			t.insertBefore(i, n);
		}
		return [o ? o.nextSibling : t.firstChild, n ? n.previousSibling : t.lastChild];
	}
}, tn = /* @__PURE__ */ Symbol("_vtc"), V = /* @__PURE__ */ Symbol("_vod"), nn = /* @__PURE__ */ Symbol("_vsh"), rn = /* @__PURE__ */ Symbol(""), an = /(?:^|;)\s*display\s*:/, on = /\s*!important$/;
function H(e, t, n) {
	if (b(n)) n.forEach((n) => H(e, t, n));
	else {
		n ??= "";
		let r = J(n) && n.endsWith("!important");
		if (t.startsWith("--")) r ? e.setProperty(t, n.replace(on, ""), "important") : e.setProperty(t, n);
		else {
			let i = function(e, t) {
				let n = cn[t];
				if (n) return n;
				let r = q(t);
				if (r !== "filter" && r in e) return cn[t] = r;
				r = u(r);
				for (let n = 0; n < sn.length; n++) {
					let i = sn[n] + r;
					if (i in e) return cn[t] = i;
				}
				return t;
			}(e, t);
			r ? e.setProperty(_(i), n.replace(on, ""), "important") : e[i] = n;
		}
	}
}
var sn = [
	"Webkit",
	"Moz",
	"ms"
], cn = {};
function ln(e, t, n, r) {
	return (t === "width" || t === "height") && n === r && J(r) && e.tagName === "TEXTAREA";
}
var un = "http://www.w3.org/1999/xlink";
function dn(e, t, n, r, i, a = st(t)) {
	r && t.startsWith("xlink:") ? n == null ? e.removeAttributeNS(un, t.slice(6, t.length)) : e.setAttributeNS(un, t, n) : n == null || a && !te(n) ? e.removeAttribute(t) : e.setAttribute(t, a ? "" : pe(n) ? String(n) : n);
}
function fn(e, t, n, r, i) {
	if (t === "innerHTML" || t === "textContent") {
		n != null && (e[t] = t === "innerHTML" ? gt(n) : n);
		return;
	}
	let a;
	if (t === "value" && (a = e.tagName) !== "PROGRESS" && !a.includes("-")) {
		let r = a === "OPTION" ? e.getAttribute("value") || "" : e.value, i = n == null ? e.type === "checkbox" ? "on" : "" : String(n);
		r === i && "_value" in e || (e.value = i), n ?? e.removeAttribute(t), e._value = n;
		return;
	}
	let o = !1;
	if (n === "" || n == null) {
		let r = typeof e[t];
		r === "boolean" ? n = te(n) : n == null && r === "string" ? (n = "", o = !0) : r === "number" && (n = 0, o = !0);
	}
	try {
		e[t] = n;
	} catch {}
	o && e.removeAttribute(i || t);
}
function pn(e, t, n, r) {
	e.addEventListener(t, n, r);
}
var mn = /* @__PURE__ */ Symbol("_vei");
function hn(e, t, n, r, i = null) {
	let a = e[mn] || (e[mn] = {}), o = a[t];
	if (r && o) o.value = r;
	else {
		let [n, s] = function(e) {
			let t, n;
			for (; (n = e.match(gn)) && !_n.test(e);) t ||= {}, e = e.slice(0, e.length - n[1].length), t[n[1].toLowerCase()] = !0;
			return [e[2] === ":" ? e.slice(3) : _(e.slice(2)), t];
		}(t);
		r ? pn(e, n, a[t] = function(e, t) {
			let n = (e) => {
				if (!e[tr]) e[tr] = ++er;
				else if (e[tr] <= n.attached) return;
				let r = n.value;
				if (b(r)) {
					let n = e.stopImmediatePropagation;
					e.stopImmediatePropagation = () => {
						n.call(e), e._stopped = !0;
					};
					let i = r.slice(), a = [e];
					for (let n = 0; n < i.length && !e._stopped; n++) {
						let e = i[n];
						e && ut(e, t, 5, a);
					}
				} else ut(r, t, 5, [e]);
			};
			return n.value = e, n.attached = er, n;
		}(r, i), s) : o && (function(e, t, n, r) {
			e.removeEventListener(t, n, r);
		}(e, n, o, s), a[t] = void 0);
	}
}
var gn = /(Once|Passive|Capture)$/, _n = /^on:?(?:Once|Passive|Capture)$/, er = 0, tr = /* @__PURE__ */ Symbol("_vts"), nr = (e) => e.charCodeAt(0) === 111 && e.charCodeAt(1) === 110 && e.charCodeAt(2) > 96 && e.charCodeAt(2) < 123, t = (e, t, n, r, i, a) => {
	let o = i === "svg";
	t === "class" ? function(e, t, n) {
		let r = e[tn];
		r && (t = (t ? [t, ...r] : [...r]).join(" ")), t == null ? e.removeAttribute("class") : n ? e.setAttribute("class", t) : e.className = t;
	}(e, r, o) : t === "style" ? function(e, t, n) {
		let r = e.style, i = J(n), a = !1;
		if (n && !i) {
			if (t) {
				if (J(t)) for (let e of t.split(";")) {
					let t = e.slice(0, e.indexOf(":")).trim();
					n[t] ?? H(r, t, "");
				}
				else for (let e in t) n[e] ?? H(r, e, "");
			}
			for (let i in n) {
				i === "display" && (a = !0);
				let o = n[i];
				o == null ? H(r, i, "") : ln(e, i, !J(t) && t ? t[i] : void 0, o) || H(r, i, o);
			}
		} else if (i) {
			if (t !== n) {
				let e = r[rn];
				e && (n += ";" + e), r.cssText = n;
			}
		} else t && e.removeAttribute("style");
		V in e && (i && t === n || (i && (a = an.test(n)), e[V] = a ? r.display : ""), e[nn] && (r.display = "none"));
	}(e, n, r) : lt(t) ? ot(t) || hn(e, t, n, r, a) : (t[0] === "." ? (t = t.slice(1), 1) : t[0] === "^" ? (t = t.slice(1), 0) : function(e, t, n, r) {
		if (r) return !!(t === "innerHTML" || t === "textContent" || t in e && nr(t) && m(n));
		if (t === "spellcheck" || t === "draggable" || t === "translate" || t === "autocorrect" || t === "sandbox" && e.tagName === "IFRAME" || t === "form" || t === "list" && e.tagName === "INPUT" || t === "type" && e.tagName === "TEXTAREA") return !1;
		if (t === "width" || t === "height") {
			let t = e.tagName;
			if (t === "IMG" || t === "VIDEO" || t === "CANVAS" || t === "SOURCE") return !1;
		}
		return nr(t) && J(n) ? !1 : t in e;
	}(e, t, r, o)) ? (fn(e, t, r), t !== "value" && t !== "checked" && t !== "selected" || e.tagName.includes("-") || dn(e, t, r, o, a, t !== "value")) : e._isVueCE && (function(e, t) {
		let n = e._def.props;
		if (!n) return !1;
		let r = q(t);
		return Array.isArray(n) ? n.some((e) => q(e) === r) : Object.keys(n).some((e) => q(e) === r);
	}(e, t) || e._def.__asyncLoader && (/[A-Z]/.test(t) || !J(r))) ? fn(e, q(t), r, a, t) : (t === "true-value" ? e._trueValue = r : t === "false-value" && (e._falseValue = r), dn(e, t, r, o));
}, ir = {}, ar = typeof HTMLElement < "u" ? HTMLElement : class {}, or = class e extends ar {
	constructor(e, t = {}, n = di) {
		super(), this._def = e, this._props = t, this._createApp = n, this._isVueCE = !0, this._instance = null, this._app = null, this._nonce = this._def.nonce, this._connected = !1, this._resolved = !1, this._patching = !1, this._dirty = !1, this._numberProps = null, this._styleChildren = /* @__PURE__ */ new WeakSet(), this._styleAnchors = /* @__PURE__ */ new WeakMap(), this._ob = null, this.shadowRoot && n !== di ? this._root = this.shadowRoot : e.shadowRoot === !1 ? this._root = this : (this.attachShadow(g({}, e.shadowRootOptions, { mode: "open" })), this._root = this.shadowRoot);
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
		this._connected = !1, pt(() => {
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
			if (n && !b(n)) for (let e in n) {
				let t = n[e];
				(t === Number || t && t.type === Number) && (e in this._props && (this._props[e] = ge(this._props[e])), (i ||= /* @__PURE__ */ Object.create(null))[q(e)] = !0);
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
		if (t) for (let e in t) ce(this, e) || Object.defineProperty(this, e, { get: () => d(t[e]) });
	}
	_resolveProps(e) {
		let { props: t } = e, n = b(t) ? t : Object.keys(t || {});
		for (let e of Object.keys(this)) e[0] !== "_" && n.includes(e) && this._setProp(e, this[e]);
		for (let e of n.map(q)) Object.defineProperty(this, e, {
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
		let t = this.hasAttribute(e), n = t ? this.getAttribute(e) : ir, r = q(e);
		t && this._numberProps && this._numberProps[r] && (n = ge(n)), this._setProp(r, n, !1, !0);
	}
	_getProp(e) {
		return this._props[e];
	}
	_setProp(e, t, n = !0, r = !1) {
		if (t !== this._props[e] && (this._dirty = !0, t === ir ? delete this._props[e] : (this._props[e] = t, e === "key" && this._app && (this._app._ceVNode.key = t)), r && this._instance && this._update(), n)) {
			let n = this._ob;
			n && (this._processMutations(n.takeRecords()), n.disconnect()), t === !0 ? this.setAttribute(_(e), "") : typeof t == "string" || typeof t == "number" ? this.setAttribute(_(e), t + "") : t || this.removeAttribute(_(e)), n && n.observe(this, { attributes: !0 });
		}
	}
	_update() {
		let e = this._createVNode();
		this._app && (e.appContext = this._app._context), ui(e, this._root);
	}
	_createVNode() {
		let e = {};
		this.shadowRoot || (e.onVnodeMounted = e.onVnodeUpdated = this._renderSlots.bind(this));
		let t = v(this._def, g(e, this._props));
		return this._instance || (t.ce = (e) => {
			this._instance = e, e.ce = this, e.isCE = !0;
			let t = (e, t) => {
				this.dispatchEvent(new CustomEvent(e, nt(t[0]) ? g({ detail: t }, t[0]) : { detail: t }));
			};
			e.emit = (e, ...n) => {
				t(e, n), _(e) !== e && t(_(e), n);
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
	return b(t) ? (e) => B(t, e) : t;
};
function sr(e) {
	e.target.composing = !0;
}
function cr(e) {
	let t = e.target;
	t.composing && (t.composing = !1, t.dispatchEvent(new Event("input")));
}
var W = /* @__PURE__ */ Symbol("_assign"), lr = /* @__PURE__ */ Symbol("_initialValue");
function ur(e, t, n) {
	return t && (e = e.trim()), n && (e = me(e)), e;
}
var dr = {
	created(e, { modifiers: { lazy: t, trim: n, number: r } }, i) {
		e.parentNode && (e.type === "text" ? e[lr] = e.defaultValue.replace(/[\r\n]/g, "") : e.type === "textarea" && (e[lr] = e.defaultValue.replace(/\r\n?/g, "\n"))), e[W] = U(i);
		let a = r || i.props && i.props.type === "number";
		pn(e, t ? "change" : "input", (t) => {
			t.target.composing || e[W](ur(e.value, n, a));
		}), (n || a) && pn(e, "change", () => {
			e.value = ur(e.value, n, a);
		}), t || (pn(e, "compositionstart", sr), pn(e, "compositionend", cr), pn(e, "change", cr));
	},
	mounted(e, { value: t, modifiers: { trim: n, number: r } }) {
		let i = t ?? "", a = e[lr];
		delete e[lr], a !== void 0 && (e.type === "text" || e.type === "textarea") && e.value !== a ? e[W](ur(e.value, n, r)) : e.value = i;
	},
	beforeUpdate(e, { value: t, oldValue: n, modifiers: { lazy: r, trim: i, number: a } }, o) {
		if (e[W] = U(o), e.composing) return;
		let s = (a || e.type === "number") && !/^0\d/.test(e.value) ? me(e.value) : e.value, c = t ?? "";
		if (s === c) return;
		let l = e.getRootNode();
		(l instanceof Document || l instanceof ShadowRoot) && l.activeElement === e && e.type !== "range" && (r && t === n || i && e.value.trim() === c) || (e.value = c);
	}
}, fr = {
	deep: !0,
	created(e, t, n) {
		e[W] = U(n), pn(e, "change", () => {
			let t = e._modelValue, n = G(e), r = e.checked, i = e[W];
			if (b(t)) {
				let e = dt(t, n), a = e !== -1;
				if (r && !a) i(t.concat(n));
				else if (!r && a) {
					let n = [...t];
					n.splice(e, 1), i(n);
				}
			} else if (ue(t)) {
				let e = new Set(t);
				r ? e.add(n) : e.delete(n), i(e);
			} else i(_r(e, r));
		});
	},
	mounted: pr,
	beforeUpdate(e, t, n) {
		e[W] = U(n), pr(e, t, n);
	}
};
function pr(e, { value: t, oldValue: n }, r) {
	e._modelValue = t;
	let i;
	if (b(t)) i = dt(t, r.props.value) > -1;
	else if (ue(t)) i = t.has(r.props.value);
	else {
		if (t === n) return;
		i = rt(t, _r(e, !0));
	}
	e.checked !== i && (e.checked = i);
}
var mr = {
	created(e, { value: t }, n) {
		e.checked = rt(t, n.props.value), e[W] = U(n), pn(e, "change", () => {
			e[W](G(e));
		});
	},
	beforeUpdate(e, { value: t, oldValue: n }, r) {
		e[W] = U(r), t !== n && (e.checked = rt(t, r.props.value));
	}
}, hr = {
	deep: !0,
	created(e, { value: t, modifiers: { number: n } }, r) {
		e._modelValue = t, pn(e, "change", () => {
			let t = Array.prototype.filter.call(e.options, (e) => e.selected).map((e) => n ? me(G(e)) : G(e)), r = e.multiple, i = r ? ue(e._modelValue) ? new Set(t) : t : t[0], a = e._pendingValue = [r, r ? b(i) ? t.slice() : t : i];
			try {
				e[W](i);
			} finally {
				pt(() => {
					e._pendingValue === a && (e._pendingValue = void 0);
				});
			}
		}), e[W] = U(r);
	},
	mounted(e, { value: t, modifiers: { number: n } }) {
		gr(e, t, n);
	},
	beforeUpdate(e, { value: t }, n) {
		e._modelValue = t, e[W] = U(n);
	},
	updated(e, { value: t, modifiers: { number: n } }) {
		let r = e._pendingValue;
		e._pendingValue = void 0, r && r[0] === e.multiple && function(e, t, n) {
			if (!n || b(e)) return rt(e, t);
			if (ue(e)) {
				if (e.size !== t.length) return !1;
				for (let n of t) if (!e.has(n)) return !1;
				return !0;
			}
			return !1;
		}(t, r[1], r[0]) || gr(e, t, n);
	}
};
function gr(e, t, n = !1) {
	let r = e.multiple, i = b(t);
	if (!r || i || ue(t)) {
		for (let a = 0, o = e.options.length; a < o; a++) {
			let o = e.options[a], s = G(o);
			if (r) {
				if (i) {
					let e = typeof s;
					o.selected = e === "string" || e === "number" ? t.some((e) => String(e) === String(s)) : dt(t, s) > -1;
				} else o.selected = t.has(s) || n && typeof s == "string" && t.has(me(s));
			} else if (rt(G(o), t)) {
				e.selectedIndex !== a && (e.selectedIndex = a);
				return;
			}
		}
		!r && e.selectedIndex !== -1 && (e.selectedIndex = -1);
	}
}
function G(e) {
	return "_value" in e ? e._value : e.value;
}
function _r(e, t) {
	let n = t ? "_trueValue" : "_falseValue";
	return n in e ? e[n] : t;
}
var ei = {
	created(e, t, n) {
		ti(e, t, n, null, "created");
	},
	mounted(e, t, n) {
		ti(e, t, n, null, "mounted");
	},
	beforeUpdate(e, t, n, r) {
		ti(e, t, n, r, "beforeUpdate");
	},
	updated(e, t, n, r) {
		ti(e, t, n, r, "updated");
	}
};
function ti(e, t, n, r, i) {
	let a = function(e, t) {
		switch (e) {
			case "SELECT": return hr;
			case "TEXTAREA": return dr;
			default: switch (t) {
				case "checkbox": return fr;
				case "radio": return mr;
				default: return dr;
			}
		}
	}(e.tagName, n.props && n.props.type)[i];
	a && a(e, t, n, r);
}
var ni = [
	"ctrl",
	"shift",
	"alt",
	"meta"
], ri = {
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
	exact: (e, t) => ni.some((n) => e[`${n}Key`] && !t.includes(n))
}, ii = (e, t) => {
	if (!e) return e;
	let n = e._withMods ||= {}, r = t.join(".");
	return n[r] || (n[r] = ((n, ...r) => {
		for (let e = 0; e < t.length; e++) {
			let r = ri[t[e]];
			if (r && r(n, t)) return;
		}
		return e(n, ...r);
	}));
}, ai = {
	esc: "escape",
	space: " ",
	up: "arrow-up",
	left: "arrow-left",
	right: "arrow-right",
	down: "arrow-down",
	delete: "backspace"
}, oi = (e, t) => {
	let n = e._withKeys ||= {}, r = t.join("."), i = n[r];
	if (i) return i;
	let a = t.some((e) => e === "left" || e === "right");
	return n[r] = ((n) => {
		if (!("key" in n)) return a ? e(n) : void 0;
		let r = _(n.key);
		if (t.some((e) => e === r || ai[e] === r)) return e(n);
	});
}, si = /* @__PURE__ */ g({ patchProp: t }, e), ci;
function li() {
	return ci ||= it(si);
}
var ui = ((...e) => {
	li().render(...e);
}), di = ((...e) => {
	let t = li().createApp(...e), { mount: n } = t;
	return t.mount = (e) => {
		let r = J(e) ? document.querySelector(e) : e;
		if (!r) return;
		let i = t._component;
		m(i) || i.render || i.template || (i.template = r.innerHTML), r.nodeType === 1 && (r.textContent = "");
		let a = n(r, !1, function(e) {
			if (e instanceof SVGElement) return "svg";
			if (typeof MathMLElement == "function" && e instanceof MathMLElement) return "mathml";
		}(r));
		return r instanceof Element && (r.removeAttribute("v-cloak"), r.setAttribute("data-v-app", "")), a;
	}, t;
});
// node_modules/reka-ui/dist/shared/disabledAttr.js
function fi(e) {
	return typeof e == "string" && !e.includes("-");
}
function pi(e, t, n) {
	return !n && t !== "template" && fi(t) ? e || void 0 : e;
}
var mi = [
	"button",
	"input",
	"select",
	"textarea",
	"fieldset",
	"option",
	"optgroup"
];
function K(e, t) {
	let n = t.disabled;
	return n != null && n !== !1 && t["aria-disabled"] === void 0 && t.ariaDisabled === void 0 && fi(e) && e !== "template" && !mi.includes(e) ? "true" : void 0;
}
// node_modules/reka-ui/node_modules/@vueuse/shared/dist/index.js
var k = typeof window < "u" && typeof document < "u";
typeof WorkerGlobalScope < "u" && globalThis instanceof WorkerGlobalScope;
var hi = (e) => e !== void 0;
k && window.document, k && window.navigator, k && window.location;
function gi(e) {
	let t = se(e);
	return t?.$el ?? t;
}
function _i(e, t, n, r = {}) {
	var i, a;
	let { clone: o = !1, passive: s = !1, eventName: c, deep: l = !1, defaultValue: u, shouldEmit: d } = r, f = de(), p = n || f?.emit || (f == null || (i = f.$emit) == null ? void 0 : i.bind(f)) || (f == null || (a = f.proxy) == null || (a = a.$emit) == null ? void 0 : a.bind(f?.proxy)), N = c;
	t ||= "modelValue", N ||= `update:${t.toString()}`;
	let h = (e) => o ? typeof o == "function" ? o(e) : function(e) {
		return JSON.parse(JSON.stringify(e));
	}(e) : e, te = () => hi(e[t]) ? h(e[t]) : u, ne = (e) => {
		d ? d(e) && p(N, e) : p(N, e);
	};
	if (s) {
		let n = L(te()), r = !1;
		return ee(() => e[t], (e) => {
			r || (r = !0, n.value = h(e), pt(() => r = !1));
		}), ee(n, (n) => {
			!r && (n !== e[t] || l) && ne(n);
		}, { deep: l }), n;
	}
	return T({
		get() {
			return te();
		},
		set(e) {
			ne(e);
		}
	});
}
// node_modules/reka-ui/dist/shared/renderSlotFragments.js
function ea(e) {
	return e ? e.flatMap((e) => e.type === D ? ea(e.children) : [e]) : [];
}
// node_modules/reka-ui/dist/Primitive/Primitive.js
var ta = [
	"area",
	"img",
	"input"
];
function na(e) {
	return !!e && typeof e == "object" && (!!e.template || na(e.extends) || Array.isArray(e.mixins) && e.mixins.some(na));
}
var ra = /^[a-z][\w.-]*$/i, ia = /^(?:script|iframe|frame|frameset|object|embed|applet|base|link|meta|noscript)$/i, aa = /[_.]/, oa = /*#__PURE__*/ y({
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
		let { attrs: t, slots: n } = de(), r = oe(e);
		return () => {
			let e = r.as;
			if (r.asChild || e === "template") return (
			// node_modules/reka-ui/dist/Primitive/Slot.js
			function(e, t) {
				if (!t.default) return null;
				let n = ea(t.default()), r = n.findIndex((e) => e.type !== le);
				if (r === -1) return n;
				let i = n[r], a = i.props ? C(e, i.props) : e;
				a !== e && delete a.ref;
				let o = fe({
					...i,
					props: {}
				}, a);
				o.props.disabled === !1 && fi(o.type) && (o.props.disabled = void 0);
				let s = K(o.type, o.props);
				return s && (o.props["aria-disabled"] = s), n.length === 1 ? o : (n[r] = o, n);
			})(t, n);
			if (typeof e == "string" && ta.includes(e)) return F(e, t);
			let i = (typeof e == "string" ? !ra.test(e) || ia.test(e) || !e.includes("-") && aa.test(e) : e && typeof e == "object" && typeof e.render != "function" && typeof e.ssrRender != "function" && typeof e.setup != "function" && ((e.__v_isVNode || e.__isTeleport || e.__isSuspense || e.__isKeepAlive || Object.hasOwn(e, "__v_raw")) && !Object.values(e).some((e) => typeof e == "function") || na(e))) ? "div" : e, a = K(i, t);
			return F(i, a ? {
				...t,
				"aria-disabled": a
			} : t, { default: n.default });
		};
	}
});
// node_modules/reka-ui/dist/shared/resolveElement.js
function sa(e) {
	if (e && "$el" in e && ["#text", "#comment"].includes(e.$el?.nodeName)) {
		let t = e.$.subTree;
		for (; t.component;) t = t.component.subTree;
		let n = e.$el.nextElementSibling;
		return t.anchor && n && n.compareDocumentPosition(t.anchor) & 4 ? n : void 0;
	}
	return gi(e);
}
// node_modules/reka-ui/dist/shared/useForwardExpose.js
function ca() {
	let e = de(), t = L(), n = T(() => o());
	function r() {
		a(t.value?.$), n.value !== o() && s(t);
	}
	h(r);
	let i;
	function a(e) {
		for (; e; e = e.subTree?.component) e.type === oa && !e.props.asChild && e.props.as !== "template" || (i ??= /* @__PURE__ */ new WeakSet()).has(e) || (i.add(e), h(r, e));
	}
	function o() {
		return sa(t.value);
	}
	if (!k) return {
		forwardRef: (e) => {
			t.value = e;
		},
		currentRef: t,
		currentElement: n
	};
	let c = Object.assign({}, e.exposed), l = {};
	for (let t in e.props) Object.defineProperty(l, t, {
		enumerable: !0,
		configurable: !0,
		get: () => e.props[t]
	});
	if (Object.keys(c).length > 0) for (let e in c) Object.defineProperty(l, e, {
		enumerable: !0,
		configurable: !0,
		get: () => c[e]
	});
	Object.defineProperty(l, "$el", {
		enumerable: !0,
		configurable: !0,
		get: () => {
			let n = t.value;
			return n ? n instanceof Element ? n : n.$el : e.vnode.el;
		}
	}), e.exposed = l;
	let u, d, f = [];
	return {
		forwardRef: function(r) {
			if (r && r === u && r.$.exposed === d && r.$.vnode.el && function(e) {
				let t = 0;
				for (let n in e) if (f[t++] !== n) return !1;
				return t === f.length;
			}(d)) {
				t.value = r;
				return;
			}
			let i = !r || "$el" in r && !(r.$ ? r.$.vnode.el : r.$el);
			if (t.value = i ? null : r, u = void 0, d = void 0, f = [], i) e.exposed = l, n.value;
			else if (a(r.$), !(r instanceof Element) && !Object.hasOwn(r, "$el")) {
				let n = r.$.exposed, i = l;
				for (let e in n) {
					f.push(e), i === l && (i = Object.defineProperties({}, Object.getOwnPropertyDescriptors(l)));
					let n = Object.getOwnPropertyDescriptor(l, e);
					Object.defineProperty(i, e, {
						enumerable: !0,
						configurable: !0,
						get: () => {
							let r = t.value, i = r instanceof Element ? void 0 : r?.$?.exposed;
							return i && e in i ? i[e] : n?.get?.();
						}
					});
				}
				e.exposed = i, u = r, d = n;
			}
		},
		currentRef: t,
		currentElement: n
	};
}
// node_modules/reka-ui/dist/shared/useAgentRegistration.js
var n = Symbol.for("reka-ui:agent"), ua = globalThis[n] ||= {}, 
// node_modules/reka-ui/dist/VisuallyHidden/VisuallyHidden.js
da = /* @__PURE__ */ y({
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
		return (n, r) => (w(), I(d(oa), {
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
			default: o(() => [p(n.$slots, "default")]),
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
fa = /* @__PURE__ */ y({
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
			let e = L();
			return {
				primitiveElement: e,
				currentElement: T(() => sa(e.value))
			};
		})(), i = T(() => t.checked ?? t.value);
		return ee(i, (e, n) => {
			if (!r.value) return;
			let i = r.value, a = window.HTMLInputElement.prototype, o = t.checked === void 0 ? "value" : "checked", s = Object.getOwnPropertyDescriptor(a, o).set;
			if (s && e !== n) {
				let t = new Event("input", { bubbles: !0 }), n = new Event("change", { bubbles: !0 });
				s.call(i, e ?? ""), i.dispatchEvent(t), i.dispatchEvent(n);
			}
		}, { flush: "post" }), (e, r) => (w(), I(da, C({
			ref_key: "primitiveElement",
			ref: n
		}, {
			...t,
			...e.$attrs
		}, { as: "input" }), null, 16));
	}
}), 
// node_modules/reka-ui/dist/VisuallyHidden/VisuallyHiddenInput.js
pa = /* @__PURE__ */ y({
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
		let t = e, n = T(() => typeof t.value == "object" && Array.isArray(t.value) && t.value.length === 0 && t.required), r = T(() => typeof t.value == "string" || typeof t.value == "number" || typeof t.value == "boolean" || t.value === null || t.value === void 0 ? [{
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
		return (i, a) => n.value ? (w(), I(fa, C({ key: e.name }, {
			...t,
			...i.$attrs
		}, {
			name: e.name,
			value: e.value
		}), null, 16, ["name", "value"])) : (w(!0), O(D, { key: 1 }, j(r.value, (e) => (w(), I(fa, C({ key: e.name }, { ref_for: !0 }, {
			...t,
			...i.$attrs
		}, {
			name: e.name,
			value: e.value
		}), null, 16, ["name", "value"]))), 128));
	}
}), 
// node_modules/reka-ui/dist/Switch/SwitchRoot.js
[ma, ha] = /*#__PURE__*/ function(e, t, n) {
	return function(e, t) {
		return [(n) => {
			let r = re(t, n);
			if (r || r === null) return r;
			throw Error(`Injection \`${t.toString()}\` not found. Component must be used within ${Array.isArray(e) ? `one of the following components: ${e.join(", ")}` : `\`${e}\``}`);
		}, (e) => (rr(t, e), e)];
	}(t, Symbol.for(`reka-ui@${e}:${t}Context`));
}("2.13.2", "SwitchRoot", void 0), ga = /* @__PURE__ */ y({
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
		let n = e, { disabled: r } = ae(n), i = (
		// node_modules/reka-ui/dist/shared/useControllableModel.js
		function(e, t, n) {
			let r = e.modelValue !== void 0, i = !1, a = _i(e, "modelValue", t, {
				defaultValue: n,
				passive: !r,
				shouldEmit: () => !i
			});
			return r ? a : (ee(a, (t) => {
				i = !1, e.modelValue !== void 0 && oe(t) !== oe(e.modelValue) && (i = !0, a.value = e.modelValue);
			}, { flush: "post" }), T({
				get: () => e.modelValue === void 0 ? a.value : e.modelValue,
				set: (e) => a.value = e
			}));
		})(n, t, n.defaultValue ?? n.falseValue), a = T(() => i.value === n.trueValue);
		function s() {
			r.value || (i.value = a.value ? n.falseValue : n.trueValue);
		}
		let { forwardRef: c, currentElement: l } = ca(), u = (
		// node_modules/reka-ui/dist/shared/useFormControl.js
		function(e) {
			return T(() => !se(e) || !!gi(e)?.closest("form"));
		})(l), f = (
		// node_modules/reka-ui/dist/shared/useForwardScopeId.js
		function() {
			let e = de()?.vnode?.scopeId;
			return e ? { [e]: "" } : {};
		})(), N = T(() => n.id && l.value ? document.querySelector(`[for="${n.id}"]`)?.innerText : void 0);
		return function(e, t, n, r, i) {
			ua.root?.(e, t, n, r, i);
		}("switch", ha({
			checked: a,
			toggleCheck: s,
			disabled: r
		}), n, l), (t, l) => (w(), O(D, null, [v(d(oa), C({
			id: e.id,
			ref: d(c),
			role: "switch",
			type: e.as === "button" ? "button" : void 0,
			value: e.value,
			"aria-label": t.$attrs["aria-label"] || N.value,
			"aria-checked": a.value,
			"aria-required": e.required,
			"data-state": a.value ? "checked" : "unchecked",
			"data-disabled": d(r) ? "" : void 0,
			"as-child": e.asChild,
			as: e.as,
			disabled: d(pi)(d(r), n.as, n.asChild)
		}, {
			...d(f),
			...t.$attrs
		}, {
			onClick: s,
			onKeydown: oi(ii(s, ["prevent"]), ["enter"])
		}), {
			default: o(() => [p(t.$slots, "default", {
				modelValue: d(i),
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
		]), d(u) && e.name ? (w(), I(d(pa), C({
			key: 0,
			type: "checkbox",
			name: e.name,
			disabled: d(r),
			required: e.required,
			value: e.value,
			checked: a.value
		}, d(f)), null, 16, [
			"name",
			"disabled",
			"required",
			"value",
			"checked"
		])) : x("v-if", !0)], 64));
	}
}), 
// node_modules/reka-ui/dist/Switch/SwitchThumb.js
_a = /* @__PURE__ */ y({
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
		let t = ma();
		return ca(), (n, r) => (w(), I(d(oa), {
			"data-state": d(t).checked.value ? "checked" : "unchecked",
			"data-disabled": d(t).disabled.value ? "" : void 0,
			"as-child": e.asChild,
			as: e.as
		}, {
			default: o(() => [p(n.$slots, "default")]),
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
eo = /*@__PURE__*/ y({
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
				let t = de(), n = Object.keys(t?.type.props ?? {}).reduce((e, n) => {
					let r = (t?.type.props[n]).default;
					return r !== void 0 && (e[n] = r), e;
				}, {}), r = [], i;
				if (t) {
					let e = i = la(0);
					a(() => {
						let n = 0;
						for (let i in t.vnode.props) if (r[n++] !== i) {
							e.value++;
							return;
						}
						n !== r.length && e.value++;
					});
				}
				let o = c(e);
				return T(() => {
					i?.value;
					let e = {}, a = t?.vnode.props ?? {};
					return r.length = 0, Object.keys(a).forEach((t) => {
						r.push(t), e[q(t)] = a[t];
					}), Object.keys({
						...n,
						...e
					}).reduce((e, t) => (o.value[t] !== void 0 && (e[t] = o.value[t]), e), {});
				});
			})(e), r = t ? (
			// node_modules/reka-ui/dist/shared/useEmitAsProps.js
			function(e) {
				let t = de(), n = t?.type.emits, r = {};
				return n?.length || console.warn(`No emitted event found. Please check component: ${t?.type.__name}`), n?.forEach((t) => {
					r[et(q(t))] = (...n) => e(t, ...n);
				}), r;
			})(t) : {};
			return T(() => ({
				...n.value,
				...r
			}));
		})(T(() => {
			let { class: e, ...t } = n;
			return t;
		}), t);
		return (e, t) => (w(), I(d(ga), C(d(r), {
			as: "button",
			type: "button",
			class: d(tt)("peer focus-visible:ring-ring focus-visible:ring-offset-background data-[state=checked]:bg-primary data-[state=unchecked]:bg-input inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border-2 border-transparent transition-colors focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:cursor-not-allowed disabled:opacity-50", n.class)
		}), {
			default: o(() => [v(d(_a), { class: "bg-background pointer-events-none block h-5 w-5 rounded-full shadow-lg ring-0 transition-transform data-[state=checked]:translate-x-5 data-[state=unchecked]:translate-x-0" })]),
			_: 1
		}, 16, ["class"]));
	}
}), 
// node_modules/@vueuse/shared/dist/index.js
r = typeof window < "u" && typeof document < "u";
typeof WorkerGlobalScope < "u" && globalThis instanceof WorkerGlobalScope;
var Y = (e) => e !== void 0;
r && window.document, r && window.navigator, r && window.location;
/* @__NO_SIDE_EFFECTS__ */
function X(e, t, n, r = {}) {
	var i, a;
	let { clone: o = !1, passive: s = !1, eventName: c, deep: l = !1, defaultValue: u, shouldEmit: d } = r, f = de(), p = n || f?.emit || (f == null || (i = f.$emit) == null ? void 0 : i.bind(f)) || (f == null || (a = f.proxy) == null || (a = a.$emit) == null ? void 0 : a.bind(f?.proxy)), N = c;
	t ||= "modelValue", N ||= `update:${t.toString()}`;
	let h = (e) => o ? typeof o == "function" ? o(e) : function(e) {
		return JSON.parse(JSON.stringify(e));
	}(e) : e, te = () => Y(e[t]) ? h(e[t]) : u, ne = (e) => {
		d ? d(e) && p(N, e) : p(N, e);
	};
	if (s) {
		let n = te(), r = L(n), i = !1;
		return ee(() => e[t], (e) => {
			i || (i = !0, r.value = h(e), pt(() => i = !1));
		}), ee(r, (n) => {
			!i && (n !== e[t] || l) && ne(n);
		}, { deep: l }), r;
	}
	return T({
		get() {
			return te();
		},
		set(e) {
			ne(e);
		}
	});
}
// src/components/ui/Input.vue?vue&type=script&setup=true&lang.ts
var to = ["type", "placeholder"], 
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
		let n = e, r = /* @__PURE__ */ X(n, "modelValue", t, {
			passive: !0,
			defaultValue: n.defaultValue
		});
		return (t, i) => l((w(), O("input", {
			"onUpdate:modelValue": i[0] ||= (e) => f(r) ? r.value = e : null,
			type: e.type ?? "text",
			placeholder: e.placeholder,
			class: ft(d(tt)("border-input bg-background ring-offset-background placeholder:text-muted-foreground focus-visible:ring-ring flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:cursor-not-allowed disabled:opacity-50", n.class))
		}, null, 10, to)), [[ei, d(r)]]);
	}
}), 
// src/components/ui/Select.vue?vue&type=script&setup=true&lang.ts
no = ["id", "disabled"], 
// src/components/ui/Select.vue
ro = /*@__PURE__*/ y({
	__name: "Select",
	props: {
		modelValue: { type: String },
		class: { type: String },
		id: { type: String },
		disabled: { type: Boolean }
	},
	emits: ["update:modelValue"],
	setup(e, { emit: t }) {
		let n = e, r = /* @__PURE__ */ X(n, "modelValue", t, { passive: !0 });
		return (t, i) => (w(), O("div", { class: ft(d(tt)("relative inline-block", n.class)) }, [l(P("select", {
			id: e.id,
			"onUpdate:modelValue": i[0] ||= (e) => f(r) ? r.value = e : null,
			disabled: e.disabled,
			class: "border-input bg-background ring-offset-background focus-visible:ring-ring h-10 w-full cursor-pointer appearance-none rounded-md border py-2 pr-8 pl-3 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:cursor-not-allowed disabled:opacity-50"
		}, [p(t.$slots, "default")], 8, no), [[hr, d(r)]]), i[1] ||= P("svg", {
			class: "text-muted-foreground pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2",
			width: "10",
			height: "6",
			viewBox: "0 0 10 6",
			fill: "none",
			"aria-hidden": "true"
		}, [P("path", {
			d: "M1 1L5 5L9 1",
			stroke: "currentColor",
			"stroke-width": "1.5",
			"stroke-linecap": "round",
			"stroke-linejoin": "round"
		})], -1)], 2));
	}
}), 
// src/components/ui/Label.vue?vue&type=script&setup=true&lang.ts
io = ["for"], 
// src/components/ui/Label.vue
Q = /*@__PURE__*/ y({
	__name: "Label",
	props: {
		for: { type: String },
		class: { type: String }
	},
	setup(e) {
		return (e, t) => (w(), O("label", {
			for: e.$props.for,
			class: ft(["text-sm leading-none font-medium", e.$props.class])
		}, [p(e.$slots, "default")], 10, io));
	}
}), 
// src/components/ui/HelpText.vue?vue&type=script&setup=true&lang.ts
ao = { class: "inline_help" }, 
// src/components/ui/HelpText.vue
$ = /*@__PURE__*/ y({
	__name: "HelpText",
	setup(e) {
		return (e, t) => (w(), O("blockquote", ao, [p(e.$slots, "default")]));
	}
}), 
// src/components/TabNavigation.vue?vue&type=script&setup=true&lang.ts
oo = {
	role: "tablist",
	"aria-label": "Incus settings sections",
	class: "mb-6 flex gap-1 border-b border-border"
}, so = [
	"id",
	"aria-selected",
	"aria-controls",
	"tabindex",
	"onClick",
	"onKeydown"
], 
// src/components/TabNavigation.vue
co = /*@__PURE__*/ y({
	__name: "TabNavigation",
	props: {
		modelValue: {
			type: String,
			required: !0
		},
		modelModifiers: {}
	},
	emits: ["update:modelValue"],
	setup(e) {
		let t = N(e, "modelValue"), n = [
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
		return (e, r) => (w(), O("div", oo, [(w(), O(D, null, j(n, (e) => P("button", {
			id: `incus-tab-${e.id}`,
			key: e.id,
			role: "tab",
			type: "button",
			"aria-selected": t.value === e.id,
			"aria-controls": `incus-panel-${e.id}`,
			tabindex: t.value === e.id ? 0 : -1,
			class: ft(["-mb-px cursor-pointer border-b-[3px] px-4 py-2 text-xs font-semibold tracking-[0.08em] uppercase transition-colors", t.value === e.id ? "border-primary text-foreground" : "border-transparent text-muted-foreground hover:text-foreground"]),
			onClick: (n) => t.value = e.id,
			onKeydown: (r) => function(e, r) {
				let i = n.findIndex((e) => e.id === r), a = null;
				e.key === "ArrowRight" ? a = (i + 1) % n.length : e.key === "ArrowLeft" ? a = (i - 1 + n.length) % n.length : e.key === "Home" ? a = 0 : e.key === "End" && (a = n.length - 1), a !== null && (e.preventDefault(), t.value = n[a].id, document.getElementById(`incus-tab-${n[a].id}`)?.focus());
			}(r, e.id)
		}, E(e.label), 43, so)), 64))]));
	}
}), 
// src/lib/polling.ts
lo = 2e3;
function uo(e, t, n = {}) {
	let r = !1, i = null, a = null, o = new AbortController(), s = typeof document > "u" ? null : document, c = {
		signal: o.signal,
		isActive: () => !r && !o.signal.aborted
	}, l = () => {
		r || (a = setTimeout(() => void u(), t));
	}, u = async () => {
		if (!r) {
			if (s?.hidden) l();
			else return i ||= e(c).catch((e) => {
				c.isActive() && n.onError?.(e);
			}).finally(() => {
				i = null, l();
			});
		}
	};
	n.immediate ? u() : l();
	let d = () => {
		s?.hidden || r || i || (a && clearTimeout(a), a = null, u());
	};
	return s?.addEventListener("visibilitychange", d), {
		stop() {
			r = !0, o.abort(), a && clearTimeout(a), a = null, s?.removeEventListener("visibilitychange", d);
		},
		trigger: u
	};
}
// src/lib/configPayload.ts
function fo(e, t) {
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
var po = "query { incusConfig {\n  enabled stateDir storageDriver storageSource storagePoolName jailBridge jailSubnet jailNat jailIpv6\n  aclName aclBlock aclAllow aclDefaultEgress aclDefaultIngress jailProfile jailImage jailNesting jailCpu jailMemory\n  jailWorkspaceRoot jailAgentUid jailAgentGid jailBindMounts tsAuthKeyConfigured dashboardWidgetEnable\n} }", mo = "query { incusHealthy incusPluginHealth { status message } jails { name status ipv4 cpuUsageNs memoryUsageBytes memoryTotalBytes } }", ho = "mutation($input: IncusConfigInput!) { updateIncusConfig(input: $input) { enabled } }", go = "mutation($name: String!, $action: JailAction!) { setJailState(name: $name, action: $action) }", _o = "mutation($name: String!) { deleteJail(name: $name) }", es = "mutation($name: String!, $image: String, $allowSudo: Boolean) { launchJail(name: $name, image: $image, allowSudo: $allowSudo) }", ts = "query($name: String!) { jailDetail(name: $name) { name profiles imageOs imageRelease imageDescription storagePool networkBridge cpuLimit cpuLimitIsOverride memoryLimit memoryLimitIsOverride workspaceHostPath workspaceIsOverride sudoEnabled } }", ns = "mutation($name: String!) { grantJailSudo(name: $name) }", rs = "mutation($name: String!, $command: String!) { startPrivilegedCommand(name: $name, command: $command) }", is = "query($id: String!) { privilegedCommandStatus(id: $id) { id command status exitCode stdout stderr message } }", as = "mutation($name: String!, $hostPath: String!) { setJailWorkspace(name: $name, hostPath: $hostPath) }", os = "mutation($name: String!) { clearJailWorkspace(name: $name) }", ss = "mutation($name: String!, $cpu: String, $memory: String) { setJailLimits(name: $name, cpu: $cpu, memory: $memory) }", cs = "mutation($distro: String!, $release: String!, $packages: [String!]!, $alias: String!, $basedOn: String, $postInstallCommands: [String!]) { buildJailImage(distro: $distro, release: $release, packages: $packages, alias: $alias, basedOn: $basedOn, postInstallCommands: $postInstallCommands) }", ls = "mutation($alias: String!) { deleteJailImage(alias: $alias) }", us = "query($query: String!, $distro: String, $release: String) { searchAllPackages(query: $query, distro: $distro, release: $release) { results { ecosystem name description version } errors { ecosystem message } } }", ds = "query($buildId: String!) { jailImageBuildStatus(buildId: $buildId) { id status alias distro release packages logTail error } }", fs = "query { builderPresets { name distro release packages } }", ps = "mutation($input: BuilderPresetInput!) { saveBuilderPreset(input: $input) { name } }", ms = "mutation($name: String!) { deleteBuilderPreset(name: $name) }", hs = "query { jailImages { alias distro release packages isMaster basedOn createdAt } }", gs = "mutation($alias: String!, $isMaster: Boolean!) { setMasterImage(alias: $alias, isMaster: $isMaster) { alias isMaster } }", _s = "mutation { pruneStaleImageRecords }", ec = "mutation($name: String!) { migrateJailWorkspace(name: $name) }", tc = "mutation($name: String!, $formula: String!) { installHomebrewFormula(name: $name, formula: $formula) }", nc = "query($id: String!) { homebrewInstallStatus(id: $id) { id formula status message } }", 
// src/App.vue?vue&type=script&setup=true&lang.ts
rc = { class: "unapi w-full max-w-4xl text-foreground xl:max-w-6xl 2xl:max-w-[1600px] min-[1920px]:max-w-[1880px] min-[2560px]:max-w-[2200px]" }, ic = {
	key: 0,
	class: "py-8 text-muted-foreground"
}, ac = {
	key: 0,
	role: "alert",
	class: "mb-4 rounded-md border border-destructive/50 bg-destructive/10 px-4 py-3 text-sm text-destructive"
}, oc = {
	key: 1,
	role: "alert",
	"data-testid": "incus-degraded",
	class: "mb-4 rounded-md border border-orange bg-orange/10 px-4 py-3 text-sm"
}, sc = { class: "mt-1" }, cc = { class: "mb-6 flex items-center gap-3 border-b border-border pb-4" }, lc = { class: "ml-auto flex items-center gap-3" }, uc = {
	key: 2,
	id: "incus-panel-builder",
	role: "tabpanel",
	"aria-labelledby": "incus-tab-builder",
	tabindex: "0"
}, dc = { class: "grid grid-cols-1 items-start gap-6 xl:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)]" }, fc = { class: "mb-6 rounded-lg border border-border bg-card p-4 xl:mb-0" }, pc = {
	key: 0,
	class: "mb-3 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, mc = {
	key: 1,
	class: "text-sm text-muted-foreground"
}, hc = {
	key: 2,
	class: "mb-3 flex flex-wrap gap-2"
}, gc = ["onClick"], _c = { class: "font-mono text-muted-foreground" }, el = ["onClick"], tl = { class: "flex gap-2" }, nl = { class: "mt-5 border-t border-border pt-4" }, rl = { class: "mb-2 flex items-center justify-between gap-3" }, il = {
	key: 0,
	class: "mb-3 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, al = {
	key: 1,
	class: "mb-3 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs"
}, ol = {
	key: 2,
	class: "text-sm text-muted-foreground"
}, sl = {
	key: 3,
	class: "flex flex-col gap-2"
}, cl = { class: "min-w-0 flex-1" }, ll = { class: "flex items-center gap-2" }, ul = { class: "font-mono text-[13px] font-medium" }, dl = { class: "text-xs text-muted-foreground" }, fl = { class: "mt-0.5 truncate text-xs text-muted-foreground" }, pl = { class: "mt-5 border-t border-border pt-4" }, ml = ["aria-expanded"], hl = {
	key: 0,
	id: "config-import-panel",
	class: "mt-3 flex flex-col gap-4"
}, gl = {
	key: 0,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, _l = {
	key: 1,
	class: "mt-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs"
}, eu = {
	key: 0,
	class: "text-foreground"
}, tu = {
	key: 1,
	class: "mt-1"
}, nu = { class: "font-mono" }, ru = {
	key: 2,
	class: "mt-1"
}, iu = {
	key: 3,
	class: "mt-1"
}, au = { class: "ml-4 list-disc text-muted-foreground" }, ou = { class: "border-t border-border pt-4" }, su = { class: "flex gap-2" }, cu = {
	key: 0,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, lu = {
	key: 1,
	class: "mt-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs"
}, uu = { class: "font-mono" }, du = { class: "border-t border-border pt-4" }, fu = { class: "flex flex-wrap gap-2" }, pu = { class: "mb-6 rounded-lg border border-border bg-card p-4" }, mu = {
	key: 0,
	class: "mb-4 rounded-md border border-destructive/50 bg-destructive/10 px-4 py-3 text-sm text-destructive"
}, hu = {
	key: 1,
	class: "mb-4 flex items-center gap-2 rounded-md border border-primary/40 bg-primary/10 px-3 py-2 text-xs"
}, gu = { class: "font-mono font-medium" }, _u = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, ed = { class: "flex justify-self-end gap-2" }, td = ["value"], nd = { class: "flex justify-self-end gap-2" }, rd = ["value"], id = { class: "mt-5 border-t border-border pt-4" }, ad = {
	key: 0,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, od = {
	key: 1,
	class: "mt-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs text-muted-foreground"
}, sd = {
	key: 2,
	class: "mt-2 text-xs text-muted-foreground"
}, cd = {
	key: 3,
	class: "mt-2 flex max-h-64 flex-col gap-1 overflow-y-auto"
}, ld = { class: "min-w-0 flex-1" }, ud = { class: "font-mono font-medium" }, dd = {
	key: 0,
	class: "ml-1.5 font-mono text-muted-foreground"
}, fd = {
	key: 1,
	class: "truncate text-muted-foreground"
}, pd = {
	key: 1,
	class: "shrink-0 text-muted-foreground"
}, md = {
	key: 4,
	class: "mt-2 text-xs text-muted-foreground"
}, hd = {
	key: 5,
	class: "mt-3"
}, gd = { class: "flex flex-wrap gap-1.5" }, _d = ["aria-label", "onClick"], ef = {
	key: 6,
	class: "mt-3"
}, tf = { class: "flex flex-col gap-1" }, nf = { class: "flex-1" }, rf = ["aria-label", "onClick"], af = { class: "mt-4" }, of = { class: "mt-4 flex justify-end" }, sf = { class: "rounded-lg border border-border bg-card p-4" }, cf = {
	key: 0,
	class: "flex items-center gap-2 rounded-md border border-neutral-800 bg-neutral-950 px-3 py-2.5"
}, lf = {
	key: 1,
	class: "flex flex-col gap-4"
}, uf = { class: "mb-2 flex items-center justify-between gap-3" }, df = { class: "flex items-center gap-2" }, ff = { class: "text-sm font-medium" }, pf = { class: "text-xs text-muted-foreground" }, mf = {
	key: 0,
	class: "mb-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, hf = { class: "flex items-center gap-2 rounded-t-md border border-b-0 border-neutral-800 bg-neutral-950 px-3 py-1.5" }, gf = { class: "font-mono text-[11px] text-neutral-400" }, _f = { class: "max-h-48 overflow-auto rounded-b-md border border-neutral-800 bg-neutral-950 p-2.5 text-xs font-mono whitespace-pre-wrap text-neutral-200" }, ep = {
	key: 3,
	id: "incus-panel-jails",
	role: "tabpanel",
	"aria-labelledby": "incus-tab-jails",
	tabindex: "0"
}, tp = { class: "mb-6 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6" }, np = { class: "rounded-lg border border-border bg-card p-3" }, rp = { class: "mt-1 font-mono text-xl" }, ip = { class: "rounded-lg border border-border bg-card p-3" }, ap = { class: "mt-1 font-mono text-xl" }, op = { class: "rounded-lg border border-border bg-card p-3" }, sp = { class: "mt-1 font-mono text-xl" }, cp = { class: "rounded-lg border border-border bg-card p-3" }, lp = { class: "mt-1.5" }, up = { class: "rounded-lg border border-border bg-card p-3" }, dp = { class: "mt-1 font-mono text-xl" }, fp = { class: "rounded-lg border border-border bg-card p-3" }, pp = { class: "mt-1 font-mono text-xl" }, mp = {
	key: 0,
	viewBox: "0 0 80 24",
	width: "80",
	height: "24",
	class: "mt-1 text-primary",
	preserveAspectRatio: "none"
}, hp = ["points"], gp = { class: "mb-6 grid grid-cols-1 items-start gap-4 xl:grid-cols-2" }, _p = { class: "rounded-lg border border-border bg-card p-4" }, em = { class: "grid grid-cols-2 gap-3 sm:grid-cols-3 xl:grid-cols-2 2xl:grid-cols-3" }, tm = { class: "mt-1 font-mono text-sm" }, nm = { class: "mt-1 font-mono text-sm" }, rm = { class: "mt-1 font-mono text-sm" }, im = { class: "mt-1 font-mono text-sm" }, am = { class: "mt-1 font-mono text-sm" }, om = { class: "rounded-lg border border-border bg-card p-4" }, sm = { class: "flex flex-col gap-3 sm:flex-row sm:items-end" }, cm = { class: "flex-1" }, lm = { class: "flex-1" }, um = { value: "" }, dm = ["value"], fm = {
	key: 0,
	class: "mt-2 text-xs text-destructive"
}, pm = { class: "mt-3 flex items-center gap-2.5" }, mm = { class: "rounded-lg border border-border bg-card p-4" }, hm = { class: "mb-4 flex items-center justify-between gap-3" }, gm = {
	key: 0,
	class: "text-sm text-muted-foreground"
}, _m = { class: "mb-3 text-xs text-muted-foreground" }, eh = { class: "grid grid-cols-1 gap-4 xl:grid-cols-2" }, th = { class: "flex flex-wrap items-center justify-between gap-2" }, nh = { class: "flex min-w-0 items-center gap-2" }, rh = { class: "truncate font-mono text-[13px] font-medium" }, ih = {
	key: 0,
	class: "shrink-0 inline-flex items-center rounded-full bg-unraid-green-200 px-1.5 py-0.5 text-[10px] font-semibold text-unraid-green-800",
	title: "This container's IPv4 falls within the configured subnet."
}, ah = { class: "shrink-0 font-mono text-xs text-muted-foreground" }, oh = { class: "mt-3 grid grid-cols-2 gap-3" }, sh = ["title"], ch = { class: "mt-1 flex items-center gap-2" }, lh = { class: "h-1.5 w-16 overflow-hidden rounded-full bg-muted" }, uh = { class: "font-mono text-[13px]" }, dh = {
	key: 0,
	viewBox: "0 0 80 24",
	width: "60",
	height: "18",
	class: "text-primary",
	preserveAspectRatio: "none"
}, fh = ["points"], ph = { class: "mt-1 flex items-center gap-2" }, mh = { class: "font-mono text-[13px]" }, hh = {
	key: 0,
	viewBox: "0 0 80 24",
	width: "60",
	height: "18",
	class: "text-primary",
	preserveAspectRatio: "none"
}, gh = ["points"], _h = {
	key: 0,
	class: "mt-1 h-1 w-20 overflow-hidden rounded-full bg-muted"
}, eg = { class: "mt-3 flex flex-wrap gap-2" }, tg = {
	key: 0,
	class: "mt-3 rounded-md border border-border bg-muted/30 p-3"
}, ng = {
	key: 0,
	class: "text-xs text-muted-foreground"
}, rg = { class: "grid grid-cols-2 gap-3 sm:grid-cols-4" }, ig = { class: "mt-1 font-mono text-xs" }, ag = { class: "mt-1 font-mono text-xs" }, og = { class: "mt-1 font-mono text-xs" }, sg = { class: "mt-1 font-mono text-xs" }, cg = { class: "mt-4 grid grid-cols-1 gap-3 border-t border-border pt-3 sm:grid-cols-2" }, lg = { class: "flex flex-wrap items-end gap-2" }, ug = { class: "flex gap-1.5" }, dg = { class: "flex gap-1.5" }, fg = { class: "flex gap-2" }, pg = {
	key: 0,
	class: "mt-3 flex flex-wrap items-center gap-3 rounded-md border border-orange-500/40 bg-orange-500/10 px-3 py-2 text-xs"
}, mg = {
	key: 1,
	class: "mt-2 rounded-md border border-destructive/50 bg-destructive/10 px-3 py-2 text-xs text-destructive"
}, hg = { class: "mt-4 border-t border-border pt-3" }, gg = { class: "mb-1 flex items-center gap-1.5 text-xs font-medium" }, _g = { class: "mt-4 border-t border-border pt-3" }, e_ = { class: "flex flex-wrap gap-2" }, t_ = {
	key: 0,
	class: "mt-1.5 text-xs text-unraid-green-800"
}, n_ = {
	key: 1,
	class: "mt-1.5 text-xs text-destructive"
}, r_ = { class: "mt-4 border-t border-border pt-3" }, i_ = { class: "flex flex-wrap gap-2" }, a_ = {
	key: 0,
	class: "mt-2"
}, o_ = {
	key: 0,
	class: "mt-1 max-h-40 overflow-auto rounded-md border border-neutral-800 bg-neutral-950 p-2 text-[11px] whitespace-pre-wrap text-neutral-200"
}, s_ = {
	key: 4,
	id: "incus-panel-config",
	role: "tabpanel",
	"aria-labelledby": "incus-tab-config",
	tabindex: "0"
}, c_ = { class: "columns-1 gap-4 xl:columns-2" }, l_ = { class: "mb-4 break-inside-avoid rounded-lg border border-border bg-card p-4" }, u_ = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, d_ = { class: "mt-4 border-t border-border pt-4" }, f_ = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, p_ = { class: "mb-4 break-inside-avoid rounded-lg border border-border bg-card p-4" }, m_ = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, h_ = { class: "mt-4 border-t border-border pt-4" }, g_ = {
	key: 0,
	class: "mb-2 flex flex-wrap gap-1.5"
}, __ = ["aria-label", "onClick"], e1 = { class: "flex gap-2" }, t1 = {
	key: 1,
	class: "mt-1.5 text-xs text-destructive"
}, n1 = { class: "mt-4" }, r1 = {
	key: 0,
	class: "mb-2 flex flex-wrap gap-1.5"
}, i1 = ["aria-label", "onClick"], a1 = { class: "flex gap-2" }, o1 = {
	key: 1,
	class: "mt-1.5 text-xs text-destructive"
}, s1 = { class: "mt-4 border-t border-border pt-4" }, c1 = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, l1 = { class: "flex justify-self-end gap-2" }, u1 = { class: "mb-4 break-inside-avoid rounded-lg border border-border bg-card p-4" }, d1 = { class: "grid max-w-xl grid-cols-[1fr_auto] items-center gap-y-4" }, f1 = {
	key: 0,
	class: "col-span-2 -mt-2 text-xs text-destructive"
}, p1 = {
	key: 1,
	class: "col-span-2 -mt-2 text-xs text-destructive"
}, m1 = { class: "mt-4 border-t border-border pt-4" }, h1 = { class: "mb-8 flex justify-end" }, g1 = 5e3, _1 = "__other__", e0 = "__other__", t0 = 400, 
// src/main.ts
n0 = /* @__PURE__ */ function(e, t, n) {
	let r = y(e, t);
	nt(r) && (r = g({}, r, t));
	class i extends or {
		constructor(e) {
			super(r, e, n);
		}
	}
	return i.def = r, i;
}(/*@__PURE__*/ y({
	__name: "App",
	setup(e) {
		let t = he(() => import("./incus-settings-Terminal-DvplpEq4.js")), n = L("jails"), r = L(!0), a = L(!1), s = L(null), c = L(!1), u = L(null), p = T(() => c.value && u.value?.status === "degraded"), N = L([]), h = L(""), te = T(() => {
			var e = h.value;
			return e.trim() ? mr.test(e.trim()) ? "" : `"${e}" isn't a valid container name — letters, digits, and hyphens only, can't start or end with a hyphen.` : "";
		}), re = T(() => hr(g.jailCpu)), ae = T(() => gr(g.jailMemory)), oe = L(""), se = L(!1), ce = L(null), g = ne({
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
		}), { runningJails: _, stoppedJailsCount: le, totalMemoryUsageBytes: ue, totalCpuUsageNs: de, fleetHistory: fe, formatDuration: pe, formatBytes: me, formatMemory: b, memoryFillPct: ge, updateCpuSamplesAndHistory: et, cpuRateLabel: tt, cpuRatePct: nt, cpuRateSuffix: rt, jailCpuHistory: it, totalCpuRateLabel: ot, sparklinePoints: st } = (
		// src/composables/useResourceMetrics.ts
		function(e, t) {
			let n = ne(/* @__PURE__ */ new Map()), r = ne(/* @__PURE__ */ new Map()), i = L([]), a = ne(/* @__PURE__ */ new Map()), o = T(() => e.value.filter((e) => e.status.toLowerCase() === "running"));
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
				stoppedJailsCount: T(() => e.value.length - o.value.length),
				totalMemoryUsageBytes: T(() => o.value.reduce((e, t) => e + Number(t.memoryUsageBytes ?? 0), 0)),
				totalCpuUsageNs: T(() => o.value.reduce((e, t) => e + BigInt(t.cpuUsageNs ?? "0"), 0n)),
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
					let t = Date.now(), o = 0, s = !1, l = 0, u = 0;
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
								let d = c(i), p = r.get(i.name) ?? [];
								p.push({
									atMs: t,
									cpuPct: e,
									memPct: d
								}), p.length > 30 && p.shift(), r.set(i.name, p), i.status.toLowerCase() === "running" && (o += e, s = !0, d !== null && (l += d, u++));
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
						memPct: u ? l / u : null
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
		})(N, () => g.jailCpu), q = T(() => g.storageDriver === "zfs"), lt = L(!1), ut = L(""), J = L(!1), m = !1;
		async function dt() {
			let e = await M(po);
			m && (Object.assign(g, e.incusConfig), g.jailIpv6 = "none");
		}
		let pt = 0;
		async function F() {
			let e = ++pt;
			try {
				let t = await M(mo);
				if (e !== pt) return;
				c.value = t.incusHealthy, u.value = t.incusPluginHealth ?? null, N.value = t.jails, et();
			} catch {
				if (e !== pt) return;
				c.value = !1, u.value = null;
			}
		}
		i(async () => {
			m = !0;
			try {
				if (await dt(), !m || (await F(), !m)) return;
				await Promise.all([lv(), hv()]);
			} catch (e) {
				if (!m) return;
				s.value = e instanceof Error ? e.message : String(e);
			} finally {
				m && (r.value = !1);
			}
			m && n.value === "jails" && ui();
		}), ee(n, (e) => {
			e === "jails" ? (F(), ui()) : di();
		});
		async function y() {
			a.value = !0, s.value = null;
			try {
				let e = fo(g, {
					replacement: ut.value,
					clear: J.value
				});
				await M(ho, { input: e }), (J.value || ut.value) && (g.tsAuthKeyConfigured = !J.value, ut.value = "", J.value = !1), await F();
			} catch (e) {
				s.value = e instanceof Error ? e.message : String(e);
			} finally {
				a.value = !1;
			}
		}
		async function mt(e, t) {
			s.value = null;
			try {
				await M(go, {
					name: e,
					action: t
				}), await F();
			} catch (e) {
				s.value = e instanceof Error ? e.message : String(e);
			}
		}
		async function ht(e) {
			if (confirm(`Delete container "${e}"? This cannot be undone.`)) {
				s.value = null;
				try {
					await M(_o, { name: e }), await F();
				} catch (e) {
					s.value = e instanceof Error ? e.message : String(e);
				}
			}
		}
		let gt = L(!1);
		async function _t() {
			if (confirm("Delete every stopped container? Running containers are never touched. This cannot be undone.")) {
				gt.value = !0, s.value = null;
				try {
					(await M("mutation { deleteStoppedJails }")).deleteStoppedJails.length === 0 && (s.value = "No stopped containers to delete."), await F();
				} catch (e) {
					s.value = e instanceof Error ? e.message : String(e);
				} finally {
					gt.value = !1;
				}
			}
		}
		async function en() {
			if (h.value.trim() && !te.value) {
				s.value = null;
				try {
					await M(es, {
						name: h.value.trim(),
						image: oe.value || null,
						allowSudo: se.value
					}), h.value = "", se.value = !1, await F();
				} catch (e) {
					s.value = e instanceof Error ? e.message : String(e);
				}
			}
		}
		let R = L(!1), { detailsJailName: z, jailDetail: B, detailLoading: tn, detailError: V, editCpuLimit: nn, editMemoryLimit: rn, editWorkspacePath: an, toggleJailDetails: on, loadJailDetail: H } = (
		// src/composables/useJailDetail.ts
		function(e) {
			let t = L(null), n = L(null), r = L(!1), i = L(""), a = L(""), o = L(""), s = L(""), c = 0;
			async function l(e) {
				let l = ++c;
				r.value = !0, i.value = "";
				try {
					let r = await M(ts, { name: e });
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
			tr(), hn.value = !1, cr(), or.value = !1, mn.value = "", gn.value = "", _n.value = "", ar.value = "", U.value = null;
		});
		async function sn() {
			if (!z.value) return;
			let e = hr(nn.value);
			if (e) V.value = e;
			else {
				R.value = !0, V.value = "";
				try {
					await M(ss, {
						name: z.value,
						cpu: nn.value.trim()
					}), await H(z.value);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e);
				} finally {
					R.value = !1;
				}
			}
		}
		async function cn() {
			if (!z.value) return;
			let e = gr(rn.value);
			if (e) V.value = e;
			else {
				R.value = !0, V.value = "";
				try {
					await M(ss, {
						name: z.value,
						memory: rn.value.trim()
					}), await H(z.value);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e);
				} finally {
					R.value = !1;
				}
			}
		}
		async function ln() {
			if (z.value) {
				nn.value = "", rn.value = "", R.value = !0, V.value = "";
				try {
					await M(ss, {
						name: z.value,
						cpu: "",
						memory: ""
					}), await H(z.value);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e);
				} finally {
					R.value = !1;
				}
			}
		}
		async function un() {
			if (z.value && an.value.trim()) {
				R.value = !0, V.value = "";
				try {
					await M(as, {
						name: z.value,
						hostPath: an.value.trim()
					}), await H(z.value);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e);
				} finally {
					R.value = !1;
				}
			}
		}
		async function dn() {
			if (z.value) {
				R.value = !0, V.value = "";
				try {
					await M(os, { name: z.value }), await H(z.value);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e);
				} finally {
					R.value = !1;
				}
			}
		}
		let fn = L(!1);
		async function pn() {
			if (z.value) {
				fn.value = !0, V.value = "";
				try {
					await M(ec, { name: z.value }), await H(z.value);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e);
				} finally {
					fn.value = !1;
				}
			}
		}
		let mn = L(""), hn = L(!1), gn = L(""), _n = L(""), er = null;
		function tr() {
			er !== null && (er.stop(), er = null);
		}
		async function nr() {
			if (!z.value || !mn.value.trim()) return;
			let e = z.value;
			tr(), hn.value = !0, gn.value = "", _n.value = "";
			try {
				let t = (await M(tc, {
					name: e,
					formula: mn.value.trim()
				})).installHomebrewFormula;
				er = uo(async (n) => {
					try {
						let r = await M(nc, { id: t });
						if (!n.isActive() || z.value !== e) return;
						let i = r.homebrewInstallStatus;
						if (!i || i.status === "running") return;
						tr(), hn.value = !1, i.status === "success" ? (gn.value = i.message, mn.value = "") : _n.value = i.message;
					} catch (t) {
						if (!n.isActive() || z.value !== e) return;
						tr(), hn.value = !1, _n.value = t instanceof Error ? t.message : String(t);
					}
				}, lo);
			} catch (e) {
				_n.value = e instanceof Error ? e.message : String(e), hn.value = !1;
			}
		}
		let rr = L(!1);
		async function ir() {
			if (z.value) {
				rr.value = !0, V.value = "";
				try {
					await M(ns, { name: z.value }), await H(z.value);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e);
				} finally {
					rr.value = !1;
				}
			}
		}
		let ar = L(""), or = L(!1), U = L(null), sr = null;
		function cr() {
			sr !== null && (sr.stop(), sr = null);
		}
		async function W() {
			if (z.value && ar.value.trim()) {
				cr(), or.value = !0, U.value = null, V.value = "";
				try {
					let e = (await M(rs, {
						name: z.value,
						command: ar.value.trim()
					})).startPrivilegedCommand, t = z.value;
					sr = uo(async (n) => {
						try {
							let r = await M(is, { id: e });
							if (!n.isActive() || z.value !== t) return;
							let i = r.privilegedCommandStatus;
							if (!i || i.status === "running") return;
							cr(), or.value = !1, U.value = i;
						} catch (e) {
							if (!n.isActive() || z.value !== t) return;
							cr(), or.value = !1, V.value = e instanceof Error ? e.message : String(e);
						}
					}, lo);
				} catch (e) {
					V.value = e instanceof Error ? e.message : String(e), or.value = !1;
				}
			}
		}
		function lr(e) {
			return e.split(",").map((e) => e.trim()).filter((e) => e.length > 0);
		}
		let ur = /^[0-9a-fA-F:.]+\/\d{1,3}$/, fr = /^\d+(-\d+)?(,\d+(-\d+)?)*$/, pr = /^\d+(\.\d+)?(B|KB|MB|GB|TB|PB|KiB|MiB|GiB|TiB|PiB)?$/i, mr = /^[a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?$/;
		function hr(e) {
			return e.trim() ? fr.test(e.trim()) ? "" : `"${e}" doesn't look like a CPU limit — expected a core count (e.g. 2) or a set/range (e.g. 0-3).` : "";
		}
		function gr(e) {
			return e.trim() ? pr.test(e.trim()) ? "" : `"${e}" doesn't look like a memory limit — expected a byte count with an optional unit (e.g. 4GiB).` : "";
		}
		let G = T(() => lr(g.aclBlock)), _r = T(() => lr(g.aclAllow)), ei = L(""), ti = L(""), ni = L(""), ri = L("");
		function ai() {
			let e = ei.value.trim();
			ni.value = "", e && (ur.test(e) ? G.value.includes(e) ? ni.value = `${e} is already in the list.` : (g.aclBlock = [...G.value, e].join(","), ei.value = "") : ni.value = `"${e}" doesn't look like a CIDR — expected e.g. 10.0.0.0/8 or fd00::/8.`);
		}
		function si() {
			let e = ti.value.trim();
			ri.value = "", e && (ur.test(e) ? _r.value.includes(e) ? ri.value = `${e} is already in the list.` : (g.aclAllow = [..._r.value, e].join(","), ti.value = "") : ri.value = `"${e}" doesn't look like a CIDR — expected e.g. 100.64.0.0/10 or fd00::/8.`);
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
			di(), li = uo(F, g1);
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
		}, K = L("debian"), k = L(""), hi = L(""), gi = L(""), _i = T(() => K.value === _1), ea = T(() => k.value === e0), ta = T(() => _i.value ? hi.value : K.value), na = T(() => ea.value ? gi.value : k.value), ra = T(() => pi[K.value] ?? []);
		ee(K, () => {
			let e = pi[K.value];
			k.value = e && e.length > 0 ? e[0].value : e0, gi.value = "";
		});
		{
			let e = pi[K.value];
			k.value = e && e.length > 0 ? e[0].value : e0;
		}
		let ia = L(""), aa = L(""), oa = L(!1), sa = L(null), ca = L([]), la = L(null), ua = L(!1);
		function da() {
			let e = ia.value.split(/[\n,]/).map((e) => e.trim()).filter((e) => e.length > 0);
			return Array.from(/* @__PURE__ */ new Set([...Array.from(Y), ...e]));
		}
		let fa = L(""), pa = L([]), ma = L([]), ha = L(!1), ga = L(null), _a = null, C = 0, Y = ne(/* @__PURE__ */ new Set()), X = ne(/* @__PURE__ */ new Map()), to = {
			apt: "apt",
			npm: "npm",
			pypi: "PyPI",
			brew: "brew"
		};
		function no() {
			_a && clearTimeout(_a), _a = null, ++C, fa.value.trim().length < 2 ? (pa.value = [], ma.value = [], ga.value = null) : _a = setTimeout(io, t0);
		}
		ee(fa, no), ee(K, () => {
			Y.clear(), X.clear(), no();
		});
		async function io() {
			let e = fa.value.trim();
			if (e.length < 2) return;
			let t = C;
			ha.value = !0, ga.value = null;
			try {
				let n = await M(us, {
					query: e,
					distro: ta.value,
					release: na.value
				});
				if (t !== C) return;
				pa.value = n.searchAllPackages.results, ma.value = n.searchAllPackages.errors;
			} catch (e) {
				if (t !== C) return;
				ga.value = e instanceof Error ? e.message : String(e), pa.value = [], ma.value = [];
			} finally {
				t === C && (ha.value = !1);
			}
		}
		function ao(e) {
			let t = mi[K.value]?.find((t) => t.key === e);
			if (t) for (let e of t.packages) Y.add(e);
		}
		function oo(e) {
			return e.ecosystem === "apt" ? Y.has(e.name) : e.ecosystem === "npm" ? X.has(`npm:${e.name}`) : e.ecosystem === "pypi" && X.has(`pypi:${e.name}`);
		}
		function so(e, t) {
			fi.some((t) => t.value === e) ? (K.value = e, (pi[e] ?? []).some((e) => e.value === t) ? (k.value = t, gi.value = "") : (k.value = e0, gi.value = t)) : (K.value = _1, hi.value = e, k.value = e0, gi.value = t);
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
				e ? (so(e.distro, e.release), n.distroSet = !0) : n.skipped.push(`image "${t.image}" — couldn't infer a matching distro/release, pick manually`);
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
		let a0 = L(null), o0 = L(null), s0 = L(null);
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
		let m0 = L(null), h0 = L(null), g0 = L(null), _0 = L(null);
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
		let tv = L(""), nv = L("");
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
		let av = L([]), ov = L(""), sv = L(!1), cv = L(null);
		async function lv() {
			let e = await M(fs);
			m && (av.value = e.builderPresets);
		}
		async function uv() {
			let e = ov.value.trim();
			if (e) {
				cv.value = null, sv.value = !0;
				try {
					await M(ps, { input: {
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
				await M(ms, { name: e }), await lv();
			} catch (e) {
				cv.value = e instanceof Error ? e.message : String(e);
			}
		}
		let fv = L([]), pv = L(null), mv = L(null);
		async function hv() {
			let e = await M(hs);
			m && (fv.value = e.jailImages);
		}
		async function gv(e) {
			if (e.isMaster) return;
			pv.value = null, mv.value = e.alias;
			let t = fv.value.find((e) => e.isMaster)?.alias ?? null;
			try {
				await M(gs, {
					alias: e.alias,
					isMaster: !0
				}), await M(ho, { input: { jailImage: e.alias } }), await Promise.all([hv(), dt()]);
			} catch (n) {
				await Promise.allSettled([t ? M(gs, {
					alias: t,
					isMaster: !0
				}) : M(gs, {
					alias: e.alias,
					isMaster: !1
				})]), await Promise.allSettled([hv(), dt()]), pv.value = n instanceof Error ? n.message : String(n);
			} finally {
				mv.value = null;
			}
		}
		let _v = L(null);
		async function ey(e) {
			if (confirm(`Delete image "${e.alias}"? This removes it from Incus and cannot be undone.`)) {
				pv.value = null, _v.value = e.alias;
				try {
					await M(ls, { alias: e.alias }), fv.value = fv.value.filter((t) => t.alias !== e.alias), la.value === e.alias && n0();
				} catch (e) {
					pv.value = e instanceof Error ? e.message : String(e);
				} finally {
					_v.value = null;
				}
			}
		}
		let ty = L(!1), ny = L("");
		async function ry() {
			ty.value = !0, pv.value = null, ny.value = "";
			try {
				let e = await M(_s);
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
			e.intervalId = uo(async (t) => {
				try {
					let n = await M(ds, { buildId: e.buildId });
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
			}, lo);
		}
		async function oy() {
			sa.value = null;
			let e = ta.value.trim(), t = na.value.trim(), n = aa.value.trim(), r = da();
			if (!e || !t || !n) sa.value = "Distro, release, and alias are required.";
			else {
				oa.value = !0;
				try {
					let i = {
						buildId: (await M(cs, {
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
					k.value = a && a.length > 0 ? a[0].value : e0, gi.value = "", aa.value = "", ia.value = "", Y.clear(), X.clear(), pa.value = [], fa.value = "", h0.value = null, m0.value = null, tv.value = "", nv.value = "", n0();
				} catch (e) {
					sa.value = e instanceof Error ? e.message : String(e);
				} finally {
					oa.value = !1;
				}
			}
		}
		return ie(() => {
			m = !1, ++pt, ++C;
			for (let e of ca.value) iy(e);
			di(), tr(), cr(), _a && clearTimeout(_a);
		}), (e, i) => (w(), O("div", rc, [r.value ? (w(), O("div", ic, "Loading incus configuration…")) : (w(), O(D, { key: 1 }, [
			s.value ? (w(), O("div", ac, E(s.value), 1)) : x("", !0),
			p.value ? (w(), O("div", oc, [
				i[51] ||= P("p", { class: "font-semibold" }, "Container environment setup did not finish.", -1),
				P("p", sc, E(u.value?.message), 1),
				i[52] ||= P("p", { class: "mt-1 text-muted-foreground" }, " Running containers keep the network, firewall and profile settings last applied, and recent changes to incus.cfg may not be in force. Fix the cause, then press Apply on the Config tab. ", -1)
			])) : x("", !0),
			P("header", cc, [i[54] ||= _e("<svg width=\"14\" height=\"20\" viewBox=\"0 0 10 14\" fill=\"none\" aria-hidden=\"true\" class=\"shrink-0 text-foreground\"><path d=\"M5 0L9 2.5L5 5L1 2.5Z\" fill=\"currentColor\" opacity=\"0.95\"></path><path d=\"M5 3L9 5.5L5 8L1 5.5Z\" fill=\"currentColor\" opacity=\"0.7\"></path><path d=\"M5 6L9 8.5L5 11L1 8.5Z\" fill=\"currentColor\" opacity=\"0.45\"></path><path d=\"M5 9L9 11.5L5 14L1 11.5Z\" fill=\"currentColor\" opacity=\"0.25\"></path></svg><span class=\"text-sm font-semibold tracking-[0.14em] uppercase\">Incus</span><span class=\"text-xs text-muted-foreground\">dev containers</span>", 3), P("div", lc, [v(d(at), { variant: p.value ? "orange" : c.value ? "green" : "red" }, {
				default: o(() => [S(E(p.value ? "Degraded" : c.value ? "Reachable" : "Not running"), 1)]),
				_: 1
			}, 8, ["variant"]), v(d(A), {
				size: "sm",
				variant: "outline",
				onClick: F
			}, {
				default: o(() => [...i[53] ||= [S("Refresh", -1)]]),
				_: 1
			})])]),
			v(co, {
				modelValue: n.value,
				"onUpdate:modelValue": i[0] ||= (e) => n.value = e
			}, null, 8, ["modelValue"]),
			n.value === "builder" ? (w(), O("section", uc, [
				P("div", dc, [P("div", null, [i[79] ||= P("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Starting points", -1), P("div", fc, [
					i[78] ||= P("h3", { class: "mb-2 text-sm font-semibold" }, "Presets", -1),
					cv.value ? (w(), O("p", pc, E(cv.value), 1)) : x("", !0),
					av.value.length === 0 ? (w(), O("p", mc, "Save the form below as a preset to reuse it later.")) : (w(), O("div", hc, [(w(!0), O(D, null, j(av.value, (e) => (w(), O("div", {
						key: e.name,
						class: "flex items-center gap-2 rounded-md border border-border px-2.5 py-1.5 text-xs"
					}, [
						P("button", {
							type: "button",
							class: "cursor-pointer font-medium hover:text-primary",
							onClick: (t) => function(e) {
								so(e.distro, e.release), ia.value = e.packages.join("\n"), aa.value = "", n0();
							}(e)
						}, E(e.name), 9, gc),
						P("span", _c, E(e.distro) + "/" + E(e.release), 1),
						P("button", {
							type: "button",
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							"aria-label": "Delete preset",
							onClick: (t) => dv(e.name)
						}, "✕", 8, el)
					]))), 128))])),
					P("div", tl, [
						v(d(Q), {
							for: "new-preset-name",
							class: "sr-only"
						}, {
							default: o(() => [...i[55] ||= [S("Preset name", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "new-preset-name",
							modelValue: ov.value,
							"onUpdate:modelValue": i[1] ||= (e) => ov.value = e,
							placeholder: "Preset name",
							class: "w-56"
						}, null, 8, ["modelValue"]),
						v(d(A), {
							size: "sm",
							variant: "outline",
							disabled: sv.value || !ov.value.trim(),
							onClick: uv
						}, {
							default: o(() => [S(E(sv.value ? "Saving…" : "Save as preset"), 1)]),
							_: 1
						}, 8, ["disabled"])
					]),
					v(d($), null, {
						default: o(() => [...i[56] ||= [S(" Saves distro, release, and the current package/tool list — not the alias, since that should stay unique per build. Saving under a name that already exists overwrites it. ", -1)]]),
						_: 1
					}),
					P("div", nl, [
						P("div", rl, [i[57] ||= P("h3", { class: "text-sm font-semibold" }, "Saved images", -1), fv.value.length > 0 ? (w(), I(d(A), {
							key: 0,
							size: "sm",
							variant: "outline",
							disabled: ty.value,
							onClick: ry
						}, {
							default: o(() => [S(E(ty.value ? "Checking…" : "Prune stale records"), 1)]),
							_: 1
						}, 8, ["disabled"])) : x("", !0)]),
						pv.value ? (w(), O("p", il, E(pv.value), 1)) : x("", !0),
						ny.value ? (w(), O("p", al, E(ny.value), 1)) : x("", !0),
						fv.value.length === 0 ? (w(), O("p", ol, " No images built yet — the first one you build can become the golden master. ")) : (w(), O("div", sl, [(w(!0), O(D, null, j([...fv.value].sort((e, t) => +!!t.isMaster - !!e.isMaster), (e) => {
							var t;
							return w(), O("div", {
								key: e.alias,
								class: ft(["flex items-center gap-3 rounded-md border px-3 py-2", e.isMaster ? "border-primary bg-primary/5" : "border-border"])
							}, [
								P("div", cl, [P("div", ll, [
									P("span", ul, E(e.alias), 1),
									e.isMaster ? (w(), I(d(at), {
										key: 0,
										variant: "orange"
									}, {
										default: o(() => [...i[58] ||= [S("Golden master", -1)]]),
										_: 1
									})) : x("", !0),
									P("span", dl, E(e.distro) + "/" + E(e.release), 1)
								]), P("p", fl, E((t = e.packages).length === 0 ? "no packages" : t.join(", ")), 1)]),
								v(d(A), {
									size: "sm",
									variant: "outline",
									disabled: e.isMaster || mv.value === e.alias,
									onClick: (t) => gv(e),
									title: e.isMaster ? "Current launch default; choose another image to replace it" : "New containers launch from this image by default"
								}, {
									default: o(() => [S(E(e.isMaster ? "Default" : "Set as default"), 1)]),
									_: 2
								}, 1032, [
									"disabled",
									"onClick",
									"title"
								]),
								v(d(A), {
									size: "sm",
									variant: "secondary",
									onClick: (t) => function(e) {
										so(e.distro, e.release), ia.value = e.packages.join("\n"), aa.value = "", la.value = e.alias;
									}(e)
								}, {
									default: o(() => [...i[59] ||= [S("Build variant", -1)]]),
									_: 1
								}, 8, ["onClick"]),
								v(d(A), {
									size: "sm",
									variant: "destructive",
									disabled: _v.value === e.alias,
									onClick: (t) => ey(e)
								}, {
									default: o(() => [...i[60] ||= [S("Delete", -1)]]),
									_: 1
								}, 8, ["disabled", "onClick"])
							], 2);
						}), 128))])),
						v(d($), null, {
							default: o(() => [...i[61] ||= [S(" Only one image can be the golden master at a time — marking a new one unmarks the previous. Marking it also sets it as the default image new containers launch from (Config → Container Defaults), so this is more than a label. \"Build variant\" pre-fills the form from that image's distro/release/packages so you can edit, extend, or strip it down before building a new one. \"Prune stale records\" checks every saved image still actually exists in Incus and untracks any that don't — useful if one was deleted directly via the incus CLI instead of through here. ", -1)]]),
							_: 1
						})
					]),
					P("div", pl, [P("button", {
						type: "button",
						"aria-expanded": ua.value,
						"aria-controls": "config-import-panel",
						class: "flex w-full cursor-pointer items-center gap-1.5 text-left text-sm font-semibold",
						onClick: i[2] ||= (e) => ua.value = !ua.value
					}, [
						P("span", { class: ft(["text-muted-foreground transition-transform", ua.value ? "rotate-90" : ""]) }, "▸", 2),
						i[62] ||= S(" Import from a config file ", -1),
						i[63] ||= P("span", { class: "font-normal text-xs text-muted-foreground" }, "devcontainer.json, mise.toml, .tool-versions", -1)
					], 8, ml), ua.value ? (w(), O("div", hl, [
						P("div", null, [
							i[68] ||= P("p", { class: "mb-2 text-xs text-muted-foreground" }, " devcontainer.json — maps the base image and recognized features to real packages; anything that isn't applicable to image building is reported, not silently dropped. ", -1),
							P("input", {
								ref_key: "devcontainerFileInput",
								ref: s0,
								type: "file",
								accept: ".json,application/json",
								class: "hidden",
								onChange: l0
							}, null, 544),
							v(d(A), {
								size: "sm",
								variant: "outline",
								onClick: c0
							}, {
								default: o(() => [...i[64] ||= [S("Choose devcontainer.json…", -1)]]),
								_: 1
							}),
							a0.value ? (w(), O("p", gl, E(a0.value), 1)) : x("", !0),
							o0.value ? (w(), O("div", _l, [
								o0.value.distroSet ? (w(), O("p", eu, [...i[65] ||= [
									S("Distro/release set from ", -1),
									P("span", { class: "font-mono" }, "image", -1),
									S(".", -1)
								]])) : x("", !0),
								o0.value.packagesAdded.length > 0 ? (w(), O("p", tu, [i[66] ||= S(" Packages added: ", -1), P("span", nu, E(o0.value.packagesAdded.join(", ")), 1)])) : x("", !0),
								o0.value.commandsAdded.length > 0 ? (w(), O("p", ru, E(o0.value.commandsAdded.length) + " lifecycle command(s) added below — review before building. ", 1)) : x("", !0),
								o0.value.skipped.length > 0 ? (w(), O("div", iu, [i[67] ||= P("p", { class: "text-muted-foreground" }, "Skipped (review manually):", -1), P("ul", au, [(w(!0), O(D, null, j(o0.value.skipped, (e) => (w(), O("li", { key: e }, E(e), 1))), 128))])])) : x("", !0)
							])) : x("", !0)
						]),
						P("div", ou, [
							i[73] ||= P("p", { class: "mb-2 text-xs text-muted-foreground" }, [
								S(" mise.toml / .tool-versions — pins exact tool versions by baking in "),
								P("span", { class: "font-mono" }, "mise"),
								S(" itself as a post-install step, wired system-wide so the container's actual runtime user can use the tools too. ")
							], -1),
							P("input", {
								ref_key: "miseTomlFileInput",
								ref: g0,
								type: "file",
								accept: ".toml,application/toml",
								class: "hidden",
								onChange: i[3] ||= (e) => ev(e, "toml")
							}, null, 544),
							P("input", {
								ref_key: "toolVersionsFileInput",
								ref: _0,
								type: "file",
								accept: ".tool-versions,text/plain",
								class: "hidden",
								onChange: i[4] ||= (e) => ev(e, "tool-versions")
							}, null, 544),
							P("div", su, [v(d(A), {
								size: "sm",
								variant: "outline",
								onClick: i[5] ||= (e) => g0.value?.click()
							}, {
								default: o(() => [...i[69] ||= [S("Choose mise.toml…", -1)]]),
								_: 1
							}), v(d(A), {
								size: "sm",
								variant: "outline",
								onClick: i[6] ||= (e) => _0.value?.click()
							}, {
								default: o(() => [...i[70] ||= [S("Choose .tool-versions…", -1)]]),
								_: 1
							})]),
							m0.value ? (w(), O("p", cu, E(m0.value), 1)) : x("", !0),
							h0.value ? (w(), O("p", lu, [
								i[71] ||= S(" Tools pinned: ", -1),
								P("span", uu, E(h0.value.join(", ")), 1),
								i[72] ||= S(" — see the setup commands below. ", -1)
							])) : x("", !0)
						]),
						P("div", du, [
							v(d(Q), {
								for: "dotfiles-repo",
								class: "mb-1 block"
							}, {
								default: o(() => [...i[74] ||= [S("Bootstrap dotfiles from a repo", -1)]]),
								_: 1
							}),
							i[77] ||= P("p", { class: "mb-2 text-xs text-muted-foreground" }, [
								S(" Experimental — clones the repo and hands off to "),
								P("span", { class: "font-mono" }, "mise bootstrap"),
								S(", which only applies dotfiles if that repo's own mise config declares them. ")
							], -1),
							P("div", fu, [
								v(d(Z), {
									id: "dotfiles-repo",
									modelValue: tv.value,
									"onUpdate:modelValue": i[7] ||= (e) => tv.value = e,
									class: "w-72 font-mono",
									placeholder: "git@github.com:you/dotfiles.git"
								}, null, 8, ["modelValue"]),
								v(d(Z), {
									modelValue: nv.value,
									"onUpdate:modelValue": i[8] ||= (e) => nv.value = e,
									"aria-label": "Dotfiles branch or tag (optional)",
									class: "w-32 font-mono",
									placeholder: "branch (optional)"
								}, null, 8, ["modelValue"]),
								v(d(A), {
									size: "sm",
									variant: "outline",
									disabled: !tv.value.trim(),
									onClick: rv
								}, {
									default: o(() => [...i[75] ||= [S("Add bootstrap", -1)]]),
									_: 1
								}, 8, ["disabled"]),
								X.has("mise:dotfiles-clone") ? (w(), I(d(A), {
									key: 0,
									size: "sm",
									variant: "outline",
									onClick: iv
								}, {
									default: o(() => [...i[76] ||= [S("Remove", -1)]]),
									_: 1
								})) : x("", !0)
							])
						])
					])) : x("", !0)])
				])]), P("div", null, [i[96] ||= P("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Build", -1), P("div", pu, [
					i[95] ||= P("h3", { class: "mb-4 text-base font-semibold" }, "Build container image", -1),
					sa.value ? (w(), O("div", mu, E(sa.value), 1)) : x("", !0),
					la.value ? (w(), O("div", hu, [P("span", null, [i[80] ||= S("Building variant of: ", -1), P("span", gu, E(la.value), 1)]), P("button", {
						type: "button",
						class: "ml-auto cursor-pointer text-muted-foreground hover:text-foreground",
						onClick: n0
					}, " ✕ Clear ")])) : x("", !0),
					P("div", _u, [
						v(d(Q), { for: "builder-distro" }, {
							default: o(() => [...i[81] ||= [S("Distro", -1)]]),
							_: 1
						}),
						P("div", ed, [v(d(ro), {
							id: "builder-distro",
							modelValue: K.value,
							"onUpdate:modelValue": i[9] ||= (e) => K.value = e,
							class: "w-48"
						}, {
							default: o(() => [(w(), O(D, null, j(fi, (e) => P("option", {
								key: e.value,
								value: e.value
							}, E(e.label), 9, td)), 64)), P("option", { value: _1 }, "Other… (custom)")]),
							_: 1
						}, 8, ["modelValue"]), _i.value ? (w(), I(d(Z), {
							key: 0,
							id: "builder-custom-distro",
							"aria-label": "Custom distro",
							modelValue: hi.value,
							"onUpdate:modelValue": i[10] ||= (e) => hi.value = e,
							class: "w-40 font-mono",
							placeholder: "e.g. archlinux"
						}, null, 8, ["modelValue"])) : x("", !0)]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[82] ||= [S(" The curated list is verified against distrobuilder's own real image definitions — pick \"Other\" for anything else it supports; distrobuilder covers more than this list captures. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "builder-release" }, {
							default: o(() => [...i[83] ||= [S("Release", -1)]]),
							_: 1
						}),
						P("div", nd, [v(d(ro), {
							id: "builder-release",
							modelValue: k.value,
							"onUpdate:modelValue": i[11] ||= (e) => k.value = e,
							class: "w-48"
						}, {
							default: o(() => [(w(!0), O(D, null, j(ra.value, (e) => (w(), O("option", {
								key: e.value,
								value: e.value
							}, E(e.label), 9, rd))), 128)), P("option", { value: e0 }, "Other… (custom)")]),
							_: 1
						}, 8, ["modelValue"]), ea.value ? (w(), I(d(Z), {
							key: 0,
							id: "builder-custom-release",
							"aria-label": "Custom release",
							modelValue: gi.value,
							"onUpdate:modelValue": i[12] ||= (e) => gi.value = e,
							class: "w-40 font-mono",
							placeholder: "e.g. rolling"
						}, null, 8, ["modelValue"])) : x("", !0)]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[84] ||= [S("Options change with the distro above — a custom distro always shows the free-text field here too.", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "builder-alias" }, {
							default: o(() => [...i[85] ||= [S("Alias", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "builder-alias",
							modelValue: aa.value,
							"onUpdate:modelValue": i[13] ||= (e) => aa.value = e,
							class: "w-96 justify-self-end",
							placeholder: "my-custom-image"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[86] ||= [S(" Becomes the image's name in Incus once the build succeeds — other containers (and \"build variant\") reference it by this alias, so it must be unique. Not required to match the container's own name. ", -1)]]),
							_: 1
						})
					]),
					P("div", id, [
						i[92] ||= P("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Packages & tools", -1),
						v(d(Q), {
							for: "package-search",
							class: "sr-only"
						}, {
							default: o(() => [...i[87] ||= [S("Search packages and tools", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "package-search",
							modelValue: fa.value,
							"onUpdate:modelValue": i[14] ||= (e) => fa.value = e,
							class: "w-full font-mono",
							placeholder: "Search apt, npm, PyPI, Homebrew…"
						}, null, 8, ["modelValue"]),
						v(d($), null, {
							default: o(() => [...i[88] ||= [S(" apt only searches when Debian or Ubuntu is selected above. npm and PyPI results aren't OS packages — adding one adds a setup command that runs after packages install, and auto-adds the Node.js or Python packages it needs. Homebrew results show for browsing but can't be added yet — there's no way to bootstrap Homebrew itself inside an image build. ", -1)]]),
							_: 1
						}),
						ga.value ? (w(), O("p", ad, E(ga.value), 1)) : x("", !0),
						ma.value.length > 0 ? (w(), O("p", od, [i[89] ||= S(" Some sources are unavailable right now, showing results from the rest: ", -1), (w(!0), O(D, null, j(ma.value, (e, t) => (w(), O("span", { key: e.ecosystem }, [S(E(t > 0 ? ", " : " "), 1), P("strong", null, E(to[e.ecosystem]), 1)]))), 128))])) : x("", !0),
						ha.value ? (w(), O("p", sd, "Searching…")) : pa.value.length > 0 ? (w(), O("div", cd, [(w(!0), O(D, null, j(pa.value, (e) => (w(), O("div", {
							key: `${e.ecosystem}:${e.name}`,
							class: "flex items-center gap-2 rounded-md border border-border px-2.5 py-1.5 text-xs"
						}, [
							P("span", { class: ft(["shrink-0 rounded px-1.5 py-0.5 font-mono text-[10px] font-semibold uppercase", e.ecosystem === "apt" ? "bg-primary/10 text-primary" : "bg-muted text-muted-foreground"]) }, E(to[e.ecosystem]), 3),
							P("div", ld, [
								P("span", ud, E(e.name), 1),
								e.version ? (w(), O("span", dd, E(e.version), 1)) : x("", !0),
								e.description ? (w(), O("p", fd, E(e.description), 1)) : x("", !0)
							]),
							e.ecosystem === "brew" ? (w(), O("span", pd, "not build-time yet")) : (w(), I(d(A), {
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
								default: o(() => [S(E(oo(e) ? "Added" : "+ Add"), 1)]),
								_: 2
							}, 1032, ["disabled", "onClick"]))
						]))), 128))])) : fa.value.trim().length >= 2 ? (w(), O("p", md, "No matches.")) : x("", !0),
						Y.size > 0 ? (w(), O("div", hd, [i[90] ||= P("p", { class: "mb-1.5 block text-xs font-medium" }, "Added from apt search", -1), P("div", gd, [(w(!0), O(D, null, j(Y, (e) => (w(), O("span", {
							key: e,
							class: "flex items-center gap-1.5 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [S(E(e) + " ", 1), P("button", {
							type: "button",
							"aria-label": `Remove apt package ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								Y.delete(e);
							}(e)
						}, "✕", 8, _d)]))), 128))])])) : x("", !0),
						X.size > 0 ? (w(), O("div", ef, [i[91] ||= P("p", { class: "mb-1.5 block text-xs font-medium" }, "Extra setup commands (run after packages install)", -1), P("div", tf, [(w(!0), O(D, null, j(X, ([e, t]) => (w(), O("div", {
							key: e,
							class: "flex items-center gap-2 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [P("span", nf, E(t), 1), P("button", {
							type: "button",
							"aria-label": `Remove setup command ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								X.delete(e);
							}(e)
						}, "✕", 8, rf)]))), 128))])])) : x("", !0)
					]),
					P("div", af, [
						v(d(Q), {
							for: "builder-extra-packages",
							class: "mb-1.5 block text-xs text-muted-foreground"
						}, {
							default: o(() => [...i[93] ||= [S("Anything else? (one per line, or comma-separated)", -1)]]),
							_: 1
						}),
						l(P("textarea", {
							id: "builder-extra-packages",
							"onUpdate:modelValue": i[15] ||= (e) => ia.value = e,
							rows: "2",
							class: "border-input bg-background w-full rounded-md border px-3 py-2 text-sm font-mono",
							placeholder: "e.g. htop"
						}, null, 512), [[dr, ia.value]]),
						v(d($), null, {
							default: o(() => [...i[94] ||= [S(" Exact OS package names for the selected distro's package manager — merged with anything added from search above, duplicates removed. Use this for anything search didn't turn up. ", -1)]]),
							_: 1
						})
					]),
					P("div", of, [v(d(A), {
						disabled: oa.value,
						onClick: oy
					}, {
						default: o(() => [S(E(oa.value ? "Starting…" : "Build"), 1)]),
						_: 1
					}, 8, ["disabled"])])
				])])]),
				i[100] ||= P("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Results", -1),
				P("div", sf, [
					i[99] ||= P("h3", { class: "mb-4 text-base font-semibold" }, "Builds", -1),
					v(d($), null, {
						default: o(() => [...i[97] ||= [S(" Live distrobuilder log output, streamed while a build runs. This list is client-side only and resets on page reload — successful builds still land in Saved images above, but the log history itself isn't persisted. ", -1)]]),
						_: 1
					}),
					ca.value.length === 0 ? (w(), O("div", cf, [...i[98] ||= [P("span", { class: "h-1.5 w-1.5 shrink-0 rounded-full bg-neutral-700" }, null, -1), P("span", { class: "font-mono text-[11px] text-neutral-500" }, [S(" Pick a distro and release above, then hit Build — progress and logs stream in here."), P("span", { class: "motion-safe:animate-pulse" }, "_")], -1)]])) : (w(), O("div", lf, [(w(!0), O(D, null, j(ca.value, (e) => (w(), O("div", {
						key: e.buildId,
						class: "rounded-md border border-border p-3"
					}, [
						P("div", uf, [P("div", df, [P("span", ff, E(e.alias), 1), P("span", pf, E(e.distro) + " / " + E(e.release), 1)]), v(d(at), { variant: function(e) {
							switch (e) {
								case "success": return "green";
								case "failed": return "red";
								case "running": return "orange";
								default: return "gray";
							}
						}(e.status?.status) }, {
							default: o(() => [S(E(e.status?.status ?? "queued"), 1)]),
							_: 2
						}, 1032, ["variant"])]),
						e.status?.error || e.error ? (w(), O("div", mf, E(e.status?.error || e.error), 1)) : x("", !0),
						P("div", hf, [P("span", { class: ft(["h-1.5 w-1.5 shrink-0 rounded-full", {
							"bg-emerald-500": e.status?.status === "success",
							"bg-red-500": e.status?.status === "failed",
							"bg-amber-500": e.status?.status === "running" || !e.status
						}]) }, null, 2), P("span", gf, "distrobuilder · " + E(e.buildId.slice(0, 8)), 1)]),
						P("pre", _f, E(e.status?.logTail || "Waiting for log output…"), 1)
					]))), 128))]))
				])
			])) : n.value === "jails" ? (w(), O("section", ep, [
				i[153] ||= P("p", { class: "mb-2 text-xs font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Dashboard", -1),
				P("div", tp, [
					P("div", np, [i[101] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Total Containers", -1), P("p", rp, E(N.value.length), 1)]),
					P("div", ip, [i[102] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Running", -1), P("p", ap, E(d(_).length), 1)]),
					P("div", op, [i[103] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Stopped", -1), P("p", sp, E(d(le)), 1)]),
					P("div", cp, [i[104] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Daemon", -1), P("div", lp, [v(d(at), { variant: p.value ? "orange" : c.value ? "green" : "red" }, {
						default: o(() => [S(E(p.value ? "Degraded" : c.value ? "Reachable" : "Not running"), 1)]),
						_: 1
					}, 8, ["variant"])])]),
					P("div", up, [i[105] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Memory In Use", -1), P("p", dp, E(d(me)(d(ue))), 1)]),
					P("div", fp, [
						i[106] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Total CPU (live)", -1),
						P("p", pp, E(d(ot)()), 1),
						d(fe).length >= 2 ? (w(), O("svg", mp, [P("polyline", {
							points: d(st)(d(fe), "cpuPct"),
							fill: "none",
							stroke: "currentColor",
							"stroke-width": "1.5"
						}, null, 8, hp)])) : x("", !0),
						i[107] ||= P("p", { class: "mt-0.5 text-[10px] text-muted-foreground" }, "last ~2 min, sum of running containers", -1)
					])
				]),
				v(d($), { class: "mb-6" }, {
					default: o(() => [...i[108] ||= [S(" CPU shown here is a live rate (% of one core), computed from the change in cumulative CPU time between polls every 5 seconds — not the raw counter Incus reports, which only ever goes up. The sparkline is a rolling client-side window that resets on page reload; nothing is persisted server-side. ", -1)]]),
					_: 1
				}),
				P("div", gp, [P("div", _p, [
					i[114] ||= P("h3", { class: "mb-1 text-base font-semibold" }, "Network & ACL", -1),
					i[115] ||= P("p", { class: "mb-3 text-xs text-muted-foreground" }, " The policy currently configured for every container on this bridge (from saved config, not a live probe). ", -1),
					P("div", em, [
						P("div", null, [i[109] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Bridge", -1), P("p", tm, E(g.jailBridge || "—"), 1)]),
						P("div", null, [i[110] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Subnet", -1), P("p", nm, E(g.jailSubnet || "—"), 1)]),
						P("div", null, [i[111] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "ACL Name", -1), P("p", rm, E(g.aclName || "—"), 1)]),
						P("div", null, [i[112] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Blocked Ranges", -1), P("p", im, E(lr(g.aclBlock).length) + " blocked", 1)]),
						P("div", null, [i[113] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Default Egress / Ingress", -1), P("p", am, E(g.aclDefaultEgress) + " / " + E(g.aclDefaultIngress), 1)])
					])
				]), P("div", om, [
					i[121] ||= P("h3", { class: "mb-1 text-base font-semibold" }, "Launch Container", -1),
					i[122] ||= P("p", { class: "mb-3 text-xs text-muted-foreground" }, " Applies the Container Defaults profile — no build step. Each container gets its own independent root filesystem and workspace even when launched from the same image. ", -1),
					P("div", sm, [
						P("div", cm, [v(d(Q), {
							for: "new-container-name",
							class: "mb-2 block"
						}, {
							default: o(() => [...i[116] ||= [S("Container name", -1)]]),
							_: 1
						}), v(d(Z), {
							id: "new-container-name",
							modelValue: h.value,
							"onUpdate:modelValue": i[16] ||= (e) => h.value = e,
							placeholder: "new-container-name",
							class: "w-full font-mono"
						}, null, 8, ["modelValue"])]),
						P("div", lm, [v(d(Q), {
							for: "launch-image",
							class: "mb-2 block"
						}, {
							default: o(() => [...i[117] ||= [S("Image", -1)]]),
							_: 1
						}), v(d(ro), {
							id: "launch-image",
							modelValue: oe.value,
							"onUpdate:modelValue": i[17] ||= (e) => oe.value = e,
							class: "w-full"
						}, {
							default: o(() => [P("option", um, "Default (" + E(g.jailImage || "—") + ")", 1), (w(!0), O(D, null, j(fv.value, (e) => (w(), O("option", {
								key: e.alias,
								value: e.alias
							}, E(e.alias) + E(e.isMaster ? " (golden master)" : "") + " — " + E(e.distro) + "/" + E(e.release), 9, dm))), 128))]),
							_: 1
						}, 8, ["modelValue"])]),
						v(d(A), {
							size: "sm",
							variant: "secondary",
							disabled: !!te.value,
							onClick: en
						}, {
							default: o(() => [...i[118] ||= [S("Launch", -1)]]),
							_: 1
						}, 8, ["disabled"])
					]),
					h.value && te.value ? (w(), O("p", fm, E(te.value), 1)) : x("", !0),
					P("div", pm, [v(d(eo), {
						id: "launch-allow-sudo",
						modelValue: se.value,
						"onUpdate:modelValue": i[18] ||= (e) => se.value = e
					}, null, 8, ["modelValue"]), i[119] ||= P("label", {
						for: "launch-allow-sudo",
						class: "cursor-pointer text-xs"
					}, " Allow sudo (NOPASSWD) for the agent user ", -1)]),
					v(d($), null, {
						default: o(() => [...i[120] ||= [S(" \"Default\" launches from Config → Container Defaults' image (the golden master, if one is set). Picking a specific image here launches from that image instead, just for this container — it doesn't change the default. Every launch, from any image, gets its own independent root filesystem; nothing is shared between containers built from the same source image. Sudo is off by default on purpose — the agent user having no path to root is what keeps a compromised dependency from escalating inside the container. Turning it on trades that away for convenience; you can also grant or check it later, per-container, from its Details panel. ", -1)]]),
						_: 1
					})
				])]),
				P("div", mm, [
					P("div", hm, [i[123] ||= P("h3", { class: "text-base font-semibold" }, "Containers", -1), d(le) > 0 ? (w(), I(d(A), {
						key: 0,
						size: "sm",
						variant: "outline",
						disabled: gt.value,
						onClick: _t
					}, {
						default: o(() => [S(E(gt.value ? "Deleting…" : `Delete ${d(le)} stopped`), 1)]),
						_: 1
					}, 8, ["disabled"])) : x("", !0)]),
					v(d($), null, {
						default: o(() => [...i[124] ||= [S(" \"On bridge\" means this container's address falls inside the configured subnet — a real check, not a claim that the LAN-ban ACL is actively enforced for it specifically (that's a daemon-level policy on the whole bridge, shown above under Network & ACL). Each row's mini charts are the same rolling client-side window as the summary cards above. ", -1)]]),
						_: 1
					}),
					N.value.length === 0 ? (w(), O("p", gm, " No containers yet — launch one above to get started. ")) : (w(), O(D, { key: 1 }, [P("p", _m, " Total: " + E(d(_).length) + " container" + E(d(_).length === 1 ? "" : "s") + " running, " + E(d(me)(d(ue))) + " memory, CPU time " + E(d(pe)(Number(d(de)))), 1), P("div", eh, [(w(!0), O(D, null, j(N.value, (e) => {
						var t;
						return w(), O("div", {
							key: e.name,
							class: ft(["rounded-lg border border-border p-3", d(z) === e.name ? "border-primary/50" : "border-border"])
						}, [
							P("div", th, [P("div", nh, [
								P("span", rh, E(e.name), 1),
								e.ipv4 && g.jailSubnet && e.status.toLowerCase() === "running" && function(e, t) {
									let [n, r] = t.split("/");
									if (!n || r === void 0) return !1;
									let i = Number(r);
									if (!Number.isInteger(i) || i < 0 || i > 32) return !1;
									let a = ci(e), o = ci(n);
									if (a === null || o === null) return !1;
									if (i === 0) return !0;
									let s = 0xffffffff << 32 - i >>> 0;
									return (a & s) === (o & s);
								}(e.ipv4, g.jailSubnet) ? (w(), O("span", ih, "on bridge")) : x("", !0),
								v(d(at), { variant: function(e) {
									let t = e.toLowerCase();
									return t === "running" ? "green" : t === "stopped" ? "gray" : "orange";
								}(e.status) }, {
									default: o(() => [S(E(e.status), 1)]),
									_: 2
								}, 1032, ["variant"])
							]), P("span", ah, E(e.ipv4 || "—"), 1)]),
							P("div", oh, [P("div", null, [P("p", {
								class: "text-[10px] font-semibold tracking-[0.06em] uppercase text-muted-foreground",
								title: `Live rate, % ${d(rt)()}`
							}, "CPU", 8, sh), P("div", ch, [
								P("div", lh, [d(nt)(e) === null ? x("", !0) : (w(), O("div", {
									key: 0,
									class: "h-full rounded-full bg-primary",
									style: ct({ width: d(nt)(e) + "%" })
								}, null, 4))]),
								P("span", uh, E(d(tt)(e)), 1),
								d(it)(e.name).length >= 2 ? (w(), O("svg", dh, [P("polyline", {
									points: d(st)(d(it)(e.name), "cpuPct"),
									fill: "none",
									stroke: "currentColor",
									"stroke-width": "1.5"
								}, null, 8, fh)])) : x("", !0)
							])]), P("div", null, [
								i[125] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.06em] uppercase text-muted-foreground" }, "Memory", -1),
								P("div", ph, [P("span", mh, E(d(b)(e)), 1), d(it)(e.name).length >= 2 ? (w(), O("svg", hh, [P("polyline", {
									points: d(st)(d(it)(e.name), "memPct"),
									fill: "none",
									stroke: "currentColor",
									"stroke-width": "1.5"
								}, null, 8, gh)])) : x("", !0)]),
								d(ge)(e) === null ? x("", !0) : (w(), O("div", _h, [P("div", {
									class: "h-full rounded-full bg-primary",
									style: ct({ width: d(ge)(e) + "%" })
								}, null, 4)]))
							])]),
							P("div", eg, [
								v(d(A), {
									size: "sm",
									variant: "outline",
									onClick: (t) => mt(e.name, "start")
								}, {
									default: o(() => [...i[126] ||= [S("Start", -1)]]),
									_: 1
								}, 8, ["onClick"]),
								v(d(A), {
									size: "sm",
									variant: "outline",
									onClick: (t) => mt(e.name, "stop")
								}, {
									default: o(() => [...i[127] ||= [S("Stop", -1)]]),
									_: 1
								}, 8, ["onClick"]),
								v(d(A), {
									size: "sm",
									variant: "secondary",
									disabled: e.status.toLowerCase() !== "running",
									onClick: (t) => ce.value = e.name
								}, {
									default: o(() => [...i[128] ||= [S("Console", -1)]]),
									_: 1
								}, 8, ["disabled", "onClick"]),
								v(d(A), {
									size: "sm",
									variant: "outline",
									onClick: (t) => d(on)(e.name)
								}, {
									default: o(() => [S(E(d(z) === e.name ? "Hide manage" : "Manage"), 1)]),
									_: 2
								}, 1032, ["onClick"]),
								v(d(A), {
									size: "sm",
									variant: "destructive",
									onClick: (t) => ht(e.name)
								}, {
									default: o(() => [...i[129] ||= [S("Delete", -1)]]),
									_: 1
								}, 8, ["onClick"])
							]),
							d(z) === e.name ? (w(), O("div", tg, [d(tn) ? (w(), O("p", ng, "Loading…")) : d(B) ? (w(), O(D, { key: 1 }, [
								P("div", rg, [
									P("div", null, [i[130] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Image", -1), P("p", ig, E(d(B).imageOs || "—") + " " + E(d(B).imageRelease || ""), 1)]),
									P("div", null, [i[131] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Profiles", -1), P("p", ag, E(d(B).profiles.join(", ")), 1)]),
									P("div", null, [i[132] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Storage pool", -1), P("p", og, E(d(B).storagePool || "—"), 1)]),
									P("div", null, [i[133] ||= P("p", { class: "text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Bridge", -1), P("p", sg, E(d(B).networkBridge || "—"), 1)])
								]),
								P("div", cg, [P("div", lg, [
									P("div", null, [v(d(Q), {
										for: "detail-cpu-limit",
										class: "mb-1 flex items-center gap-1.5 text-xs"
									}, {
										default: o(() => [i[135] ||= S(" CPU limit ", -1), d(B).cpuLimitIsOverride ? (w(), I(d(at), {
											key: 0,
											variant: "orange"
										}, {
											default: o(() => [...i[134] ||= [S("override", -1)]]),
											_: 1
										})) : x("", !0)]),
										_: 1
									}), P("div", ug, [v(d(Z), {
										id: "detail-cpu-limit",
										modelValue: d(nn),
										"onUpdate:modelValue": i[19] ||= (e) => f(nn) ? nn.value = e : null,
										class: "w-24 font-mono",
										placeholder: "e.g. 2"
									}, null, 8, ["modelValue"]), v(d(A), {
										size: "sm",
										variant: "outline",
										disabled: R.value,
										onClick: sn
									}, {
										default: o(() => [...i[136] ||= [S("Apply", -1)]]),
										_: 1
									}, 8, ["disabled"])])]),
									P("div", null, [v(d(Q), {
										for: "detail-memory-limit",
										class: "mb-1 flex items-center gap-1.5 text-xs"
									}, {
										default: o(() => [i[138] ||= S(" Memory limit ", -1), d(B).memoryLimitIsOverride ? (w(), I(d(at), {
											key: 0,
											variant: "orange"
										}, {
											default: o(() => [...i[137] ||= [S("override", -1)]]),
											_: 1
										})) : x("", !0)]),
										_: 1
									}), P("div", dg, [v(d(Z), {
										id: "detail-memory-limit",
										modelValue: d(rn),
										"onUpdate:modelValue": i[20] ||= (e) => f(rn) ? rn.value = e : null,
										class: "w-24 font-mono",
										placeholder: "e.g. 4GiB"
									}, null, 8, ["modelValue"]), v(d(A), {
										size: "sm",
										variant: "outline",
										disabled: R.value,
										onClick: cn
									}, {
										default: o(() => [...i[139] ||= [S("Apply", -1)]]),
										_: 1
									}, 8, ["disabled"])])]),
									d(B).cpuLimitIsOverride || d(B).memoryLimitIsOverride ? (w(), I(d(A), {
										key: 0,
										size: "sm",
										variant: "outline",
										disabled: R.value,
										onClick: ln
									}, {
										default: o(() => [...i[140] ||= [S("Use profile default", -1)]]),
										_: 1
									}, 8, ["disabled"])) : x("", !0)
								]), P("div", null, [v(d(Q), {
									for: "detail-workspace",
									class: "mb-1 flex items-center gap-1.5 text-xs"
								}, {
									default: o(() => [i[142] ||= S(" Workspace host path (/workspace) ", -1), d(B).workspaceIsOverride ? (w(), I(d(at), {
										key: 0,
										variant: "orange"
									}, {
										default: o(() => [...i[141] ||= [S("override", -1)]]),
										_: 1
									})) : x("", !0)]),
									_: 1
								}), P("div", fg, [
									v(d(Z), {
										id: "detail-workspace",
										modelValue: d(an),
										"onUpdate:modelValue": i[21] ||= (e) => f(an) ? an.value = e : null,
										class: "flex-1 font-mono"
									}, null, 8, ["modelValue"]),
									v(d(A), {
										size: "sm",
										variant: "outline",
										disabled: R.value,
										onClick: un
									}, {
										default: o(() => [...i[143] ||= [S("Apply", -1)]]),
										_: 1
									}, 8, ["disabled"]),
									d(B).workspaceIsOverride ? (w(), I(d(A), {
										key: 0,
										size: "sm",
										variant: "outline",
										disabled: R.value,
										onClick: dn
									}, {
										default: o(() => [...i[144] ||= [S("Use profile default", -1)]]),
										_: 1
									}, 8, ["disabled"])) : x("", !0)
								])])]),
								!(t = d(B)).workspaceIsOverride && t.workspaceHostPath?.endsWith("/default-workspace") ? (w(), O("div", pg, [i[145] ||= P("span", null, [
									S(" This container shares "),
									P("span", { class: "font-mono" }, "/workspace"),
									S(" with every other container still on the profile's default — file writes are live-visible between them. ")
								], -1), v(d(A), {
									size: "sm",
									variant: "outline",
									disabled: fn.value,
									onClick: pn
								}, {
									default: o(() => [S(E(fn.value ? "Isolating…" : "Isolate this container's workspace"), 1)]),
									_: 1
								}, 8, ["disabled"])])) : x("", !0),
								d(V) ? (w(), O("p", mg, E(d(V)), 1)) : x("", !0),
								v(d($), null, {
									default: o(() => [...i[146] ||= [S(" Values without an \"override\" badge are inherited straight from the container's profile and apply to every container using it. Applying here overrides just this one instance — it won't touch the profile or any other container. Memory limit changes need a restart of this container to actually take effect on a running instance (verified: clearing an override alone doesn't shrink an already-larger live cgroup limit back down). Isolating a shared workspace points it at a new, empty per-container directory — it does not copy any files already sitting in the old shared one. ", -1)]]),
									_: 1
								}),
								P("div", hg, [
									P("p", gg, [i[147] ||= S(" Sudo (agent user) ", -1), v(d(at), { variant: d(B).sudoEnabled ? "green" : "gray" }, {
										default: o(() => [S(E(d(B).sudoEnabled ? "enabled" : "disabled"), 1)]),
										_: 1
									}, 8, ["variant"])]),
									d(B).sudoEnabled ? x("", !0) : (w(), I(d(A), {
										key: 0,
										size: "sm",
										variant: "outline",
										disabled: rr.value,
										onClick: ir
									}, {
										default: o(() => [S(E(rr.value ? "Granting…" : "Grant sudo (NOPASSWD)"), 1)]),
										_: 1
									}, 8, ["disabled"])),
									v(d($), null, {
										default: o(() => [...i[148] ||= [
											S(" Off by default on purpose — this is what keeps a compromised dependency from escalating to root inside the container. Granting sudo here applies immediately to the running container and can't be un-granted from this panel (remove ", -1),
											P("span", { class: "font-mono" }, "/etc/sudoers.d/agent", -1),
											S(" manually, or via the privileged command box below, if you need to revoke it). ", -1)
										]]),
										_: 1
									})
								]),
								P("div", _g, [
									v(d(Q), {
										for: "homebrew-formula",
										class: "mb-1 block text-xs"
									}, {
										default: o(() => [...i[149] ||= [S("Install a package (Homebrew)", -1)]]),
										_: 1
									}),
									P("div", e_, [v(d(Z), {
										id: "homebrew-formula",
										modelValue: mn.value,
										"onUpdate:modelValue": i[22] ||= (e) => mn.value = e,
										class: "w-48 font-mono",
										placeholder: "e.g. wget",
										onKeydown: oi(ii(nr, ["prevent"]), ["enter"])
									}, null, 8, ["modelValue", "onKeydown"]), v(d(A), {
										size: "sm",
										variant: "outline",
										disabled: !mn.value.trim() || hn.value,
										onClick: nr
									}, {
										default: o(() => [S(E(hn.value ? "Installing…" : "Install"), 1)]),
										_: 1
									}, 8, ["disabled"])]),
									gn.value ? (w(), O("p", t_, E(gn.value), 1)) : x("", !0),
									_n.value ? (w(), O("p", n_, E(_n.value), 1)) : x("", !0),
									v(d($), null, {
										default: o(() => [...i[150] ||= [
											S(" Best-effort: bootstraps Homebrew itself under this container's non-root \"agent\" user if it isn't already present (needs bash and git inside the container), installing to ", -1),
											P("span", { class: "font-mono" }, "~/.linuxbrew", -1),
											S(" rather than Homebrew's usual shared system path — the official installer needs ", -1),
											P("span", { class: "font-mono" }, "sudo", -1),
											S(" for that path, and \"agent\" deliberately has none inside these containers. This runs against the LIVE container over exec — it isn't baked into the image, so a rebuilt or replacement container won't have it. ", -1)
										]]),
										_: 1
									})
								]),
								P("div", r_, [
									v(d(Q), {
										for: "privileged-command",
										class: "mb-1 block text-xs"
									}, {
										default: o(() => [...i[151] ||= [S("Run a privileged command", -1)]]),
										_: 1
									}),
									P("div", i_, [v(d(Z), {
										id: "privileged-command",
										modelValue: ar.value,
										"onUpdate:modelValue": i[23] ||= (e) => ar.value = e,
										class: "flex-1 font-mono",
										placeholder: "e.g. apt-get install -y htop",
										onKeydown: oi(ii(W, ["prevent"]), ["enter"])
									}, null, 8, ["modelValue", "onKeydown"]), v(d(A), {
										size: "sm",
										variant: "outline",
										disabled: !ar.value.trim() || or.value,
										onClick: W
									}, {
										default: o(() => [S(E(or.value ? "Running…" : "Run"), 1)]),
										_: 1
									}, 8, ["disabled"])]),
									U.value ? (w(), O("div", a_, [P("p", { class: ft(["text-xs", U.value.status === "success" ? "text-unraid-green-800" : "text-destructive"]) }, E(U.value.message), 3), U.value.stdout || U.value.stderr ? (w(), O("pre", o_, E([U.value.stdout, U.value.stderr].filter(Boolean).join("\n")), 1)) : x("", !0)])) : x("", !0),
									v(d($), null, {
										default: o(() => [...i[152] ||= [S(" Runs as root, mediated by you here in the UI — the container's own \"agent\" user never gets this capability, so this stays safe even with sudo left off. Good for one-off fixes (a forgotten package) without needing the sudo toggle at all. ", -1)]]),
										_: 1
									})
								])
							], 64)) : x("", !0)])) : x("", !0)
						], 2);
					}), 128))])], 64))
				])
			])) : n.value === "config" ? (w(), O("section", s_, [P("div", c_, [
				P("section", l_, [
					i[168] ||= P("p", { class: "mb-1 text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Runtime", -1),
					i[169] ||= P("h3", { class: "mb-4 text-base font-semibold" }, "Service", -1),
					P("div", u_, [
						v(d(Q), { for: "config-enabled" }, {
							default: o(() => [...i[154] ||= [S("Enable Incus", -1)]]),
							_: 1
						}),
						v(d(eo), {
							id: "config-enabled",
							modelValue: g.enabled,
							"onUpdate:modelValue": i[24] ||= (e) => g.enabled = e
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[155] ||= [
								S(" Starts incusd on array start. Leaving this off keeps the daemon — and its private-prefixed binaries under ", -1),
								P("span", { class: "font-mono" }, "/usr/local/incus/", -1),
								S(" — installed but never running. ", -1)
							]]),
							_: 1
						}),
						v(d(Q), { for: "config-dashboard-widget" }, {
							default: o(() => [...i[156] ||= [S("Show Dashboard widget", -1)]]),
							_: 1
						}),
						v(d(eo), {
							id: "config-dashboard-widget",
							modelValue: g.dashboardWidgetEnable,
							"onUpdate:modelValue": i[25] ||= (e) => g.dashboardWidgetEnable = e
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[157] ||= [S(" Shows a jail-status box (running/stopped/other counts) on Unraid's Main/Dashboard tab. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "config-state-dir" }, {
							default: o(() => [...i[158] ||= [S("Incus state directory", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-state-dir",
							modelValue: g.stateDir,
							"onUpdate:modelValue": i[26] ||= (e) => g.stateDir = e,
							class: "w-96 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[159] ||= [S(" Where incusd keeps its database, storage pool, and container state. Must be real persistent storage on the array, not tmpfs — this is the one thing that survives a reboot or plugin update. ", -1)]]),
							_: 1
						})
					]),
					P("div", d_, [i[167] ||= P("h4", { class: "mb-3 text-sm font-semibold" }, "Storage pool", -1), P("div", f_, [
						v(d(Q), { for: "config-storage-driver" }, {
							default: o(() => [...i[160] ||= [S("Storage driver", -1)]]),
							_: 1
						}),
						v(d(ro), {
							id: "config-storage-driver",
							modelValue: g.storageDriver,
							"onUpdate:modelValue": i[27] ||= (e) => g.storageDriver = e,
							class: "w-56 justify-self-end"
						}, {
							default: o(() => [...i[161] ||= [P("option", { value: "dir" }, "dir (simple, no pool required)", -1), P("option", { value: "zfs" }, "zfs (snapshots/speed, needs existing pool)", -1)]]),
							_: 1
						}, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[162] ||= [
								P("span", { class: "font-mono" }, "dir", -1),
								S(" needs no existing pool and always works — it's the default for exactly that reason. ", -1),
								P("span", { class: "font-mono" }, "zfs", -1),
								S(" gets snapshots and speed, but the pool or dataset must already exist on your system; there's no safe way to auto-create one on your array. ", -1)
							]]),
							_: 1
						}),
						q.value ? (w(), O(D, { key: 0 }, [
							v(d(Q), { for: "config-storage-source" }, {
								default: o(() => [...i[163] ||= [S("ZFS pool/dataset", -1)]]),
								_: 1
							}),
							v(d(Z), {
								id: "config-storage-source",
								modelValue: g.storageSource,
								"onUpdate:modelValue": i[28] ||= (e) => g.storageSource = e,
								class: "w-96 justify-self-end font-mono"
							}, null, 8, ["modelValue"]),
							v(d($), { class: "col-span-2" }, {
								default: o(() => [...i[164] ||= [
									S(" An existing pool or dataset path, e.g. ", -1),
									P("span", { class: "font-mono" }, "nvme/incus", -1),
									S(". A dataset under this path is created if missing, but the pool itself must already exist. ", -1)
								]]),
								_: 1
							})
						], 64)) : x("", !0),
						v(d(Q), { for: "config-storage-pool" }, {
							default: o(() => [...i[165] ||= [S("Incus storage pool name", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-storage-pool",
							modelValue: g.storagePoolName,
							"onUpdate:modelValue": i[29] ||= (e) => g.storagePoolName = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[166] ||= [S(" The name Incus itself uses for this storage pool internally — cosmetic, doesn't need to match anything else on the host. ", -1)]]),
							_: 1
						})
					])])
				]),
				P("section", p_, [
					i[195] ||= P("p", { class: "mb-1 text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Network & Access", -1),
					i[196] ||= P("h3", { class: "mb-4 text-base font-semibold" }, "Network & ACL (LAN-ban)", -1),
					i[197] ||= P("p", { class: "mb-4 text-xs text-muted-foreground" }, " Controls the bridge/subnet containers attach to and the firewall rules governing what they can reach. ", -1),
					P("div", m_, [
						v(d(Q), { for: "config-bridge" }, {
							default: o(() => [...i[170] ||= [S("Container bridge", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-bridge",
							modelValue: g.jailBridge,
							"onUpdate:modelValue": i[30] ||= (e) => g.jailBridge = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[171] ||= [S(" A dedicated NAT bridge name for containers, kept separate from Unraid's own br0 so container traffic never touches host networking directly. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "config-subnet" }, {
							default: o(() => [...i[172] ||= [S("Container subnet", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-subnet",
							modelValue: g.jailSubnet,
							"onUpdate:modelValue": i[31] ||= (e) => g.jailSubnet = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[173] ||= [S(" CIDR for the bridge. Defaults to an RFC 2544 benchmark range specifically because it won't collide with a typical home or office LAN. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "config-nat" }, {
							default: o(() => [...i[174] ||= [S("NAT", -1)]]),
							_: 1
						}),
						v(d(eo), {
							id: "config-nat",
							modelValue: g.jailNat,
							"onUpdate:modelValue": i[32] ||= (e) => g.jailNat = e
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[175] ||= [S(" Routes container traffic to the Internet through the host. Turning this off isolates containers with no outbound access at all — no Internet, no LAN. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "config-ipv6" }, {
							default: o(() => [...i[176] ||= [S("IPv6", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-ipv6",
							"model-value": "none",
							disabled: "",
							readonly: "",
							"aria-describedby": "config-ipv6-policy",
							class: "w-48 justify-self-end font-mono"
						}),
						v(d($), {
							id: "config-ipv6-policy",
							class: "col-span-2"
						}, {
							default: o(() => [...i[177] ||= [
								S(" Fixed to ", -1),
								P("span", { class: "font-mono" }, "none", -1),
								S(": IPv6 is deliberately fail-closed until the plugin can enforce isolation equivalent to the IPv4 ACL policy. Containers cannot enable it from this page. ", -1)
							]]),
							_: 1
						}),
						v(d(Q), { for: "config-acl-name" }, {
							default: o(() => [...i[178] ||= [S("ACL name", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-acl-name",
							modelValue: g.aclName,
							"onUpdate:modelValue": i[33] ||= (e) => g.aclName = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[179] ||= [S(" The name of the Incus network ACL that enforces the LAN ban — created and applied to the bridge by the array-start init script. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "config-egress" }, {
							default: o(() => [...i[180] ||= [S("Default egress action", -1)]]),
							_: 1
						}),
						v(d(ro), {
							id: "config-egress",
							modelValue: g.aclDefaultEgress,
							"onUpdate:modelValue": i[34] ||= (e) => g.aclDefaultEgress = e,
							class: "w-32 justify-self-end"
						}, {
							default: o(() => [...i[181] ||= [P("option", { value: "allow" }, "allow", -1), P("option", { value: "drop" }, "drop", -1)]]),
							_: 1
						}, 8, ["modelValue"]),
						v(d(Q), { for: "config-ingress" }, {
							default: o(() => [...i[182] ||= [S("Default ingress action", -1)]]),
							_: 1
						}),
						v(d(ro), {
							id: "config-ingress",
							modelValue: g.aclDefaultIngress,
							"onUpdate:modelValue": i[35] ||= (e) => g.aclDefaultIngress = e,
							class: "w-32 justify-self-end"
						}, {
							default: o(() => [...i[183] ||= [P("option", { value: "allow" }, "allow", -1), P("option", { value: "drop" }, "drop", -1)]]),
							_: 1
						}, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[184] ||= [S(" What happens to traffic not covered by a rule above. Egress defaults to allow (deny-list model — Internet stays reachable unless explicitly blocked); ingress defaults to drop (nothing reaches a container unsolicited). Tailscale's CGNAT range (100.64.0.0/10) is blocked by default; add only the narrow allow-hole a container genuinely needs rather than exposing the whole tailnet. ", -1)]]),
							_: 1
						})
					]),
					P("div", h_, [
						v(d(Q), {
							for: "new-blocked-cidr",
							class: "mb-1.5 block"
						}, {
							default: o(() => [...i[185] ||= [S("Blocked CIDRs (deny-list)", -1)]]),
							_: 1
						}),
						G.value.length > 0 ? (w(), O("div", g_, [(w(!0), O(D, null, j(G.value, (e) => (w(), O("span", {
							key: e,
							class: "flex items-center gap-1.5 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [S(E(e) + " ", 1), P("button", {
							type: "button",
							"aria-label": `Remove blocked CIDR ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								g.aclBlock = G.value.filter((t) => t !== e).join(",");
							}(e)
						}, "✕", 8, __)]))), 128))])) : x("", !0),
						P("div", e1, [v(d(Z), {
							id: "new-blocked-cidr",
							modelValue: ei.value,
							"onUpdate:modelValue": i[36] ||= (e) => ei.value = e,
							class: "w-full font-mono",
							placeholder: "e.g. 10.0.0.0/8",
							onKeydown: oi(ii(ai, ["prevent"]), ["enter"])
						}, null, 8, ["modelValue", "onKeydown"]), v(d(A), {
							size: "sm",
							variant: "outline",
							disabled: !ei.value.trim(),
							onClick: ai
						}, {
							default: o(() => [...i[186] ||= [S("Add", -1)]]),
							_: 1
						}, 8, ["disabled"])]),
						ni.value ? (w(), O("p", t1, E(ni.value), 1)) : x("", !0),
						v(d($), null, {
							default: o(() => [...i[187] ||= [S(" Ranges containers may not reach — this is the actual LAN ban. Add one CIDR at a time; defaults to the private IPv4 ranges (RFC 1918) plus link-local addresses. ", -1)]]),
							_: 1
						})
					]),
					P("div", n1, [
						v(d(Q), {
							for: "new-allow-cidr",
							class: "mb-1.5 block"
						}, {
							default: o(() => [...i[188] ||= [S("Allow-holes (punched before block rules)", -1)]]),
							_: 1
						}),
						_r.value.length > 0 ? (w(), O("div", r1, [(w(!0), O(D, null, j(_r.value, (e) => (w(), O("span", {
							key: e,
							class: "flex items-center gap-1.5 rounded-md border border-border px-2 py-1 font-mono text-xs"
						}, [S(E(e) + " ", 1), P("button", {
							type: "button",
							"aria-label": `Remove allowed CIDR ${e}`,
							class: "cursor-pointer text-muted-foreground hover:text-destructive",
							onClick: (t) => function(e) {
								g.aclAllow = _r.value.filter((t) => t !== e).join(",");
							}(e)
						}, "✕", 8, i1)]))), 128))])) : x("", !0),
						P("div", a1, [v(d(Z), {
							id: "new-allow-cidr",
							modelValue: ti.value,
							"onUpdate:modelValue": i[37] ||= (e) => ti.value = e,
							class: "w-full font-mono",
							placeholder: "e.g. 100.64.0.0/10",
							onKeydown: oi(ii(si, ["prevent"]), ["enter"])
						}, null, 8, ["modelValue", "onKeydown"]), v(d(A), {
							size: "sm",
							variant: "outline",
							disabled: !ti.value.trim(),
							onClick: si
						}, {
							default: o(() => [...i[189] ||= [S("Add", -1)]]),
							_: 1
						}, 8, ["disabled"])]),
						ri.value ? (w(), O("p", o1, E(ri.value), 1)) : x("", !0),
						v(d($), null, {
							default: o(() => [...i[190] ||= [S(" Exceptions punched through the block list before it's evaluated — e.g. one specific internal service (a local LLM, a search index) a container legitimately needs to reach. ", -1)]]),
							_: 1
						})
					]),
					P("div", s1, [
						i[193] ||= P("h4", { class: "mb-3 text-sm font-semibold" }, "Tailscale", -1),
						i[194] ||= P("p", { class: "mb-4 text-xs text-muted-foreground" }, " Optional — when set, new containers automatically join your tailnet using this key. ", -1),
						P("div", c1, [
							v(d(Q), { for: "tailscale-auth-key" }, {
								default: o(() => [...i[191] ||= [S("Tailscale auth key", -1)]]),
								_: 1
							}),
							P("div", l1, [
								v(d(Z), {
									id: "tailscale-auth-key",
									modelValue: ut.value,
									"onUpdate:modelValue": i[38] ||= (e) => ut.value = e,
									type: lt.value ? "text" : "password",
									class: "w-72 font-mono",
									placeholder: g.tsAuthKeyConfigured ? "Configured — enter a replacement" : "tskey-auth-…"
								}, null, 8, [
									"modelValue",
									"type",
									"placeholder"
								]),
								v(d(A), {
									size: "sm",
									variant: "outline",
									onClick: i[39] ||= (e) => lt.value = !lt.value
								}, {
									default: o(() => [S(E(lt.value ? "Hide" : "Show"), 1)]),
									_: 1
								}),
								g.tsAuthKeyConfigured ? (w(), I(d(A), {
									key: 0,
									size: "sm",
									variant: "outline",
									onClick: i[40] ||= (e) => J.value = !J.value
								}, {
									default: o(() => [S(E(J.value ? "Keep key" : "Clear on save"), 1)]),
									_: 1
								})) : x("", !0)
							]),
							v(d($), { class: "col-span-2" }, {
								default: o(() => [...i[192] ||= [S(" The stored key is write-only and is never returned to this page. A reusable or ephemeral key from your Tailscale admin console. Best-effort: if a container's image doesn't have Tailscale installed, joining is silently skipped rather than failing the launch — it never blocks a container from starting. ", -1)]]),
								_: 1
							})
						])
					])
				]),
				P("section", u1, [
					i[216] ||= P("p", { class: "mb-1 text-[10px] font-semibold tracking-[0.08em] uppercase text-muted-foreground" }, "Container Defaults", -1),
					i[217] ||= P("h3", { class: "mb-4 text-base font-semibold" }, "Defaults", -1),
					P("div", d1, [
						v(d(Q), { for: "config-profile" }, {
							default: o(() => [...i[198] ||= [S("Container profile", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-profile",
							modelValue: g.jailProfile,
							"onUpdate:modelValue": i[41] ||= (e) => g.jailProfile = e,
							class: "w-48 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[199] ||= [S(" The Incus profile new containers launch with — sets resource limits, network, and mounts, defined in the array-start init script's profile template. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "config-image" }, {
							default: o(() => [...i[200] ||= [S("Default image", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-image",
							modelValue: g.jailImage,
							"onUpdate:modelValue": i[42] ||= (e) => g.jailImage = e,
							class: "w-96 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[201] ||= [
								S(" Used when launching a container without picking a specific image — either a remote reference like ", -1),
								P("span", { class: "font-mono" }, "images:debian/trixie/cloud", -1),
								S(", or a locally-built image's alias. Marking an image as the golden master in the Builder tab sets this automatically. ", -1)
							]]),
							_: 1
						}),
						v(d(Q), { for: "config-nesting" }, {
							default: o(() => [...i[202] ||= [S("Allow nesting", -1)]]),
							_: 1
						}),
						v(d(eo), {
							id: "config-nesting",
							modelValue: g.jailNesting,
							"onUpdate:modelValue": i[43] ||= (e) => g.jailNesting = e
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[203] ||= [S(" Lets a container run Docker or Incus inside itself — needed for agents that spin up their own sandboxes, but widens what a compromised container could reach. ", -1)]]),
							_: 1
						}),
						v(d(Q), { for: "config-cpu" }, {
							default: o(() => [...i[204] ||= [S("CPU limit", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-cpu",
							modelValue: g.jailCpu,
							"onUpdate:modelValue": i[44] ||= (e) => g.jailCpu = e,
							class: "w-24 justify-self-end font-mono",
							placeholder: "empty = no cap"
						}, null, 8, ["modelValue"]),
						re.value ? (w(), O("p", f1, E(re.value), 1)) : x("", !0),
						v(d(Q), { for: "config-memory" }, {
							default: o(() => [...i[205] ||= [S("Memory limit", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-memory",
							modelValue: g.jailMemory,
							"onUpdate:modelValue": i[45] ||= (e) => g.jailMemory = e,
							class: "w-24 justify-self-end font-mono",
							placeholder: "empty = no cap"
						}, null, 8, ["modelValue"]),
						ae.value ? (w(), O("p", p1, E(ae.value), 1)) : x("", !0),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[206] ||= [
								S(" Hard resource ceiling applied via the container profile at launch — CPU as a core count (e.g. ", -1),
								P("span", { class: "font-mono" }, "2", -1),
								S("), memory with a unit (e.g. ", -1),
								P("span", { class: "font-mono" }, "4GiB", -1),
								S("). Leave either empty for no cap. ", -1)
							]]),
							_: 1
						}),
						v(d(Q), { for: "config-workspace" }, {
							default: o(() => [...i[207] ||= [S("Workspace root", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-workspace",
							modelValue: g.jailWorkspaceRoot,
							"onUpdate:modelValue": i[46] ||= (e) => g.jailWorkspaceRoot = e,
							class: "w-96 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[208] ||= [
								S(" Host directory holding per-container workspaces, bind-mounted in with idmap shifting. Must be real persistent storage — the init script refuses to start if it's tmpfs, since that would silently lose \"persistent\" data on every reboot. Prefer a real device mount (e.g. ", -1),
								P("span", { class: "font-mono" }, "/mnt/cache/appdata/...", -1),
								S(") over a ", -1),
								P("span", { class: "font-mono" }, "/mnt/user/...", -1),
								S(" path — Unraid's shfs FUSE union view generally doesn't support the idmapped-mount feature the shift needs. ", -1)
							]]),
							_: 1
						}),
						v(d(Q), { for: "config-agent-uid" }, {
							default: o(() => [...i[209] ||= [S("Agent UID", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-agent-uid",
							modelValue: g.jailAgentUid,
							"onUpdate:modelValue": i[47] ||= (e) => g.jailAgentUid = e,
							class: "w-24 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d(Q), { for: "config-agent-gid" }, {
							default: o(() => [...i[210] ||= [S("Agent GID", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-agent-gid",
							modelValue: g.jailAgentGid,
							"onUpdate:modelValue": i[48] ||= (e) => g.jailAgentGid = e,
							class: "w-24 justify-self-end font-mono"
						}, null, 8, ["modelValue"]),
						v(d($), { class: "col-span-2" }, {
							default: o(() => [...i[211] ||= [S(" The uid/gid inside each container mapped to your host user — match your own host user if you want files under the bind-mounted workspace to show correct ownership from outside the container. ", -1)]]),
							_: 1
						})
					]),
					P("div", m1, [
						i[214] ||= P("h4", { class: "mb-3 text-sm font-semibold" }, "Bind mounts", -1),
						v(d(Q), {
							for: "config-bind-mounts",
							class: "mb-2 block"
						}, {
							default: o(() => [...i[212] ||= [S("Host config bind-mounts", -1)]]),
							_: 1
						}),
						v(d(Z), {
							id: "config-bind-mounts",
							modelValue: g.jailBindMounts,
							"onUpdate:modelValue": i[49] ||= (e) => g.jailBindMounts = e,
							class: "w-full font-mono",
							placeholder: "/boot/config/plugins/incus/bind-mounts/claude:/home/agent/.claude:ro"
						}, null, 8, ["modelValue"]),
						i[215] ||= P("p", { class: "mt-2 text-xs text-muted-foreground" }, " Comma-separated host:container[:ro|rw] triples from approved roots. Mounts default to read-only; only sources beneath the workspace root may be writable. ", -1),
						v(d($), null, {
							default: o(() => [...i[213] ||= [
								S(" Copy curated agent config under ", -1),
								P("span", { class: "font-mono" }, "/boot/config/plugins/incus/bind-mounts", -1),
								S(" rather than exposing host home or system paths. Sources must resolve beneath that directory or the configured workspace root; config-root mounts are always read-only. ", -1)
							]]),
							_: 1
						})
					])
				])
			]), P("div", h1, [v(d(A), {
				disabled: a.value || !!re.value || !!ae.value,
				onClick: y
			}, {
				default: o(() => [S(E(a.value ? "Applying…" : "Apply"), 1)]),
				_: 1
			}, 8, ["disabled"])])])) : x("", !0)
		], 64)), ce.value ? (w(), I(d(t), {
			key: 2,
			"jail-name": ce.value,
			onClose: i[50] ||= (e) => ce.value = null
		}, null, 8, ["jail-name"])) : x("", !0)]));
	}
}), { shadowRoot: !1 });
customElements.get("incus-settings-app") || customElements.define("incus-settings-app", n0);
