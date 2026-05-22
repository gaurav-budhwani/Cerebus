"use client";

import React from "react";
import { Gauge, Zap, BarChart3, ShieldAlert, Settings, Terminal } from "lucide-react";

export default function Sidebar() {
  const links = [
    { name: "Live Dashboard", icon: Gauge, active: true },
    { name: "Circuit Breakers", icon: Zap, active: false },
    { name: "Rate Limiter", icon: ShieldAlert, active: false },
    { name: "Cost Ledger", icon: BarChart3, active: false },
    { name: "Gateway CLI", icon: Terminal, active: false },
  ];

  return (
    <aside className="w-64 bg-zinc-900/50 backdrop-blur-md border-r border-zinc-800/80 p-6 flex flex-col h-screen fixed left-0 top-0 z-40">
      {/* Brand Section */}
      <div className="flex items-center gap-3 mb-10">
        <div className="p-2 bg-indigo-600/20 border border-indigo-500/30 rounded-xl">
          <Zap className="h-6 w-6 text-indigo-400 animate-pulse" />
        </div>
        <div>
          <h1 className="font-bold text-lg tracking-wide text-zinc-100">CERBERUS</h1>
          <p className="text-xs text-zinc-500 font-medium">Smart API Gateway</p>
        </div>
      </div>

      {/* Navigation Links */}
      <nav className="flex-1 space-y-1">
        {links.map((link) => {
          const Icon = link.icon;
          return (
            <button
              key={link.name}
              className={`w-full flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-medium transition-all duration-200 group ${
                link.active
                  ? "bg-indigo-600/10 text-indigo-400 border border-indigo-500/20"
                  : "text-zinc-400 hover:bg-zinc-800/50 hover:text-zinc-200 border border-transparent"
              }`}
            >
              <Icon className={`h-4 w-4 transition-transform duration-200 ${
                link.active ? "text-indigo-400" : "text-zinc-500 group-hover:scale-110 group-hover:text-zinc-300"
              }`} />
              {link.name}
            </button>
          );
        })}
      </nav>

      {/* Footer Info */}
      <div className="pt-6 border-t border-zinc-800/50 flex flex-col gap-2">
        <div className="flex items-center gap-3 px-4 py-2 rounded-xl bg-zinc-950/40 border border-zinc-900">
          <Settings className="h-4 w-4 text-zinc-500" />
          <div className="text-xs">
            <p className="font-semibold text-zinc-400">Gateway Version</p>
            <p className="text-zinc-600 font-mono">v1.0.0 (Production)</p>
          </div>
        </div>
      </div>
    </aside>
  );
}
