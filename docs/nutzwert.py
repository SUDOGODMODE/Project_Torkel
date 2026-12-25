import random, itertools
W = {'K1':20,'K2':10,'K3':10,'K4':15,'K5':15,'K6':10,'K7':5,'K8':15}
OPT = ['A','B','C','D']
# Deckung je Aufgabe: 3 im Ausgangsprojekt, 2 gleiche Sprache anderes Projekt, 1 Vorlage andere Sprache, 0 nichts
T = {
 'T1 Fenster':                 dict(A=3,B=2,C=2,D=3),
 'T2 Versionen auflisten':     dict(A=3,B=3,C=1,D=3),
 'T3 Laden':                   dict(A=3,B=3,C=3,D=3),
 'T4 Pruefsumme':              dict(A=3,B=3,C=3,D=3),
 'T5 Entpacken':               dict(A=3,B=3,C=3,D=3),
 'T6 Mehrere Versionen':       dict(A=3,B=3,C=1,D=3),
 'T7 Apples Datei':            dict(A=2,B=2,C=3,D=2),
 'T8 Voraussetzungen':         dict(A=2,B=2,C=3,D=2),
 'T9 Umgebung':                dict(A=2,B=2,C=3,D=2),
 'T10 Steam installieren':     dict(A=2,B=2,C=2,D=2),
 'T11 Steam starten/beenden':  dict(A=2,B=2,C=3,D=2),
 'T12 Einstellungen':          dict(A=3,B=2,C=3,D=2),
 'T13 Protokoll':              dict(A=1,B=1,C=3,D=1),
 'T14 Tests':                  dict(A=3,B=3,C=3,D=3),
 'T15 App bauen/signieren':    dict(A=1,B=2,C=2,D=1),
 'T16 Verbindung':             dict(A=2,B=1,C=3,D=3),
}
I1 = ['T1','T3','T4','T5','T7','T8','T9','T10','T11','T12','T13','T14','T16']
def key(k): return k.split()[0]
def cover(o, only=None, t16_A_I1=True):
    s=0; n=0
    for k,v in T.items():
        if only and key(k) not in only: continue
        val = v[o]
        if only and o=='A' and key(k)=='T16': val = 3   # in I1 nutzt A das Qt-Fenster, keine Verbindung noetig
        s+=val; n+=1
    return s, 3*n
def notes(s=0.30, k4_rule='anteil', bridge=True, c_whisky=True):
    N = {o:{} for o in OPT}
    for o,v in zip(OPT,[2,4,5,3]): N[o]['K1']=v
    never_mac = dict(A=True,B=True,C=False,D=True)
    young     = dict(A=True,B=True,C=False,D=True)
    for o in OPT:
        a,b = cover(o, I1); N[o]['K2'] = 1+4*a/b - (0.5 if never_mac[o] else 0)
        a,b = cover(o);     N[o]['K3'] = 1+4*a/b - (0.5 if young[o] else 0)
    if not c_whisky:   # C als Neubau: alles nur als Code in anderen Projekten
        vals = {k:2 for k in T}; vals['T2 Versionen auflisten']=1; vals['T6 Mehrere Versionen']=1; vals['T16 Verbindung']=3
        a = sum(v for k,v in vals.items() if key(k) in I1); N['C']['K2'] = 1+4*a/(3*len(I1))
        a = sum(vals.values()); N['C']['K3'] = 1+4*a/48
    lang = dict(py=5, rs=3, sw=1)
    if k4_rule=='anteil':
        N['A']['K4']=(1-s)*lang['py']+s*lang['sw']; N['B']['K4']=(1-s)*lang['rs']+s*lang['sw']
    else:
        N['A']['K4']=5.0; N['B']['K4']=3.0
    N['C']['K4']=1.0; N['D']['K4']=3.0
    strict = dict(py=2, rs=5, sw=4); d = 0.5 if bridge else 0
    N['A']['K5']=(1-s)*strict['py']+s*strict['sw']-d; N['B']['K5']=(1-s)*strict['rs']+s*strict['sw']-d
    N['C']['K5']=4.0; N['D']['K5']=5.0
    for o,v in zip(OPT,[2,3,5,5]): N[o]['K6']=v
    for o,v in zip(OPT,[3,1,4 if c_whisky else 5,1]): N[o]['K7']=v
    for o,v in zip(OPT,[2,5,3,4]): N[o]['K8']=v
    return N
def total(N, W=W):
    sw = sum(W.values())
    return {o: sum(W[k]*N[o][k] for k in W)*100/sw for o in OPT}
def show(name, t):
    r = sorted(t.items(), key=lambda x:-x[1])
    print(f"{name}: " + ", ".join(f"{o} {v:.0f}" for o,v in r))
N = notes()
print("== Deckung ==")
for o in OPT:
    a,b = cover(o, I1); c,d = cover(o)
    print(o, f"I1 {a}/{b} ({100*a/b:.0f} %), alle {c}/{d} ({100*c/d:.0f} %), davon Stufe 3: {sum(1 for k,v in T.items() if v[o]==3)}")
print("== Noten ==")
for k in W: print(k, W[k], " ".join(f"{o} {N[o][k]:.1f}" for o in OPT))
base = total(N); show("Grundgewichtung", base)
assert abs(sum(W.values())-100)<1e-9
print("== Gegenproben ==")
def wmod(**kw):
    w=dict(W); w.update(kw); return w
show("Alle gleich", total(N, {k:1 for k in W}))
show("Ohne Mehrwert", total(N, wmod(K8=0)))
show("Mehrwert doppelt", total(N, wmod(K8=30)))
show("Fertige Mac-App doppelt", total(N, wmod(K1=40)))
show("Verstaendlichkeit doppelt", total(N, wmod(K4=30)))
show("Einfachheit+Abhaengigkeiten doppelt", total(N, wmod(K6=20,K7=10)))
show("Fehler frueh doppelt", total(N, wmod(K5=30)))
show("K2 und K3 halbiert (Doppelzaehlung)", total(N, wmod(K2=5,K3=5)))
show("Nur Sprache der Logik zaehlt (K4)", total(notes(k4_rule='logik')))
show("Ohne Abzug fuer die Verbindung (K5)", total(notes(bridge=False)))
show("Beides zugunsten B", total(notes(k4_rule='logik', bridge=False)))
show("C als Neubau ohne WhiskyKit", total(notes(c_whisky=False)))
show("Fensteranteil 10 %", total(notes(s=0.10)))
show("Fensteranteil 35 %", total(notes(s=0.35)))
print("== Schwellen B gegen C ==")
for k8 in range(15,61):
    t = total(N, wmod(K8=k8))
    if t['B']>=t['C']: print("Mehrwert-Gewicht (statt 15, Rest unveraendert, auf 100 normiert), ab dem B >= C:", k8, f"-> Anteil {100*k8/(85+k8):.0f} %"); break
for k4 in range(15,61):
    t = total(N, wmod(K4=k4))
    if t['B']>=t['C']: print("Verstaendlichkeit-Gewicht, ab dem B >= C:", k4, f"-> Anteil {100*k4/(85+k4):.0f} %"); break
print("== Zufallsproben ==")
random.seed(20261225)
def mc(n, wmode, noise):
    first = {o:0 for o in OPT}; last={o:0 for o in OPT}; ranksum={o:0 for o in OPT}; bc=0
    keys=list(W)
    for _ in range(n):
        if wmode=='frei':
            w = {k: random.expovariate(1.0) for k in keys}
        else:
            w = {k: W[k]*random.uniform(0.5,1.5) for k in keys}
        Nn = {o:{k: min(5,max(1, N[o][k]+random.uniform(-noise,noise))) for k in keys} for o in OPT}
        t = total(Nn, w)
        r = sorted(OPT, key=lambda o:-t[o])
        first[r[0]]+=1; last[r[-1]]+=1
        for i,o in enumerate(r): ranksum[o]+=i+1
        if t['B']>t['C']: bc+=1
    return {o: (100*first[o]/n, 100*last[o]/n, ranksum[o]/n) for o in OPT}, 100*bc/n
for name,wm,nz in [("Gewichte frei, Noten fest",'frei',0.0),("Gewichte +-50 %, Noten +-0.5",'nah',0.5),("Gewichte frei, Noten +-0.5",'frei',0.5),("Gewichte +-50 %, Noten +-1.0",'nah',1.0)]:
    res, bc = mc(100000, wm, nz)
    print(name+": " + "; ".join(f"{o} Erster {res[o][0]:.1f} %, Letzter {res[o][1]:.1f} %, mittl. Rang {res[o][2]:.2f}" for o in OPT) + f" | B vor C in {bc:.1f} %")
