"use client";

import React from "react";
import { Gauge, Zap, BarChart3, ShieldAlert, Settings, Terminal } from "lucide-react";

interface SidebarProps {
  activeTab: string;
  setActiveTab: (tab: string) => void;
}

export default function Sidebar({ activeTab, setActiveTab }: SidebarProps) {
  const links = [
    { name: "Live Dashboard", icon: Gauge },
    { name: "Circuit Breakers", icon: Zap },
    { name: "Rate Limiter", icon: ShieldAlert },
    { name: "Cost Ledger", icon: BarChart3 },
    { name: "Gateway CLI", icon: Terminal },
  ];

  return (
    <aside className="w-64 bg-white/80 backdrop-blur-md border-r border-zinc-200 p-6 flex flex-col h-screen fixed left-0 top-0 z-40">
      {/* Brand Section */}
      <div className="flex items-center gap-3 mb-10">
        <div className="p-2 bg-indigo-100 border border-indigo-200 rounded-xl">
          <Zap className="h-6 w-6 text-indigo-600 animate-pulse" />
        </div>
        <div>
          <h1 className="font-bold text-lg tracking-wide text-zinc-900">CERBERUS</h1>
          <p className="text-xs text-zinc-500 font-medium">Smart API Gateway</p>
        </div>
      </div>

      {/* Navigation Links */}
      <nav className="flex-1 space-y-1">
        {links.map((link) => {
          const Icon = link.icon;
          const isActive = link.name === activeTab;
          return (
            <button
              key={link.name}
              onClick={() => setActiveTab(link.name)}
              className={`w-full flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-medium transition-all duration-200 group ${
                isActive
                  ? "bg-indigo-50 text-indigo-700 border border-indigo-100"
                  : "text-zinc-600 hover:bg-zinc-100 hover:text-zinc-900 border border-transparent"
              }`}
            >
              <Icon className={`h-4 w-4 transition-transform duration-200 ${
                isActive ? "text-indigo-600" : "text-zinc-400 group-hover:scale-110 group-hover:text-zinc-600"
              }`} />
              {link.name}
            </button>
          );
        })}
      </nav>

      {/* Footer Info */}
      <div className="pt-6 border-t border-zinc-200 flex flex-col gap-2">
        <div className="flex items-center gap-3 px-4 py-2 rounded-xl bg-zinc-50 border border-zinc-200">
          <Settings className="h-4 w-4 text-zinc-400" />
          <div className="text-xs">
            <p className="font-semibold text-zinc-600">Gateway Version</p>
            <p className="text-zinc-500 font-mono">v1.0.0 (Production)</p>
          </div>
        </div>
      </div>
    </aside>
  );
}
