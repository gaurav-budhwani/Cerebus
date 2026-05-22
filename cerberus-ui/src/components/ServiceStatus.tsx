"use client";

import React from "react";
import { Activity, AlertTriangle, CheckCircle, ShieldAlert } from "lucide-react";

interface ServiceStatusProps {
  state: "CLOSED" | "OPEN" | "HALF-OPEN";
}

export default function ServiceStatus({ state }: ServiceStatusProps) {
  const stateConfigs = {
    CLOSED: {
      color: "text-emerald-400",
      bg: "bg-emerald-500/10",
      border: "border-emerald-500/20",
      pulse: "bg-emerald-400",
      label: "Operational",
      desc: "All requests are passing normal authorization checks and routing seamlessly.",
      icon: CheckCircle,
    },
    OPEN: {
      color: "text-rose-400",
      bg: "bg-rose-500/10",
      border: "border-rose-500/20",
      pulse: "bg-rose-400",
      label: "Tripped (Open)",
      desc: "Downstream API is suffering consecutive failures. Gateway is short-circuiting requests with 503 errors.",
      icon: ShieldAlert,
    },
    "HALF-OPEN": {
      color: "text-amber-400",
      bg: "bg-amber-500/10",
      border: "border-amber-500/20",
      pulse: "bg-amber-400",
      label: "Testing (Half-Open)",
      desc: "Cooldown period expired. Gateway is letting sample traffic through to evaluate downstream health.",
      icon: AlertTriangle,
    },
  }[state] || {
    color: "text-zinc-400",
    bg: "bg-zinc-500/10",
    border: "border-zinc-500/20",
    pulse: "bg-zinc-400",
    label: "Unknown",
    desc: "Breaker state cannot be verified.",
    icon: Activity,
  };

  const Icon = stateConfigs.icon;

  return (
    <div className="bg-zinc-900/40 backdrop-blur-md border border-zinc-800/80 rounded-2xl p-6 shadow-xl relative overflow-hidden group">
      <div className="flex items-center justify-between mb-4">
        <h3 className="font-bold text-zinc-100 text-base">Circuit Breaker</h3>
        <div className={`flex items-center gap-2 px-3 py-1 rounded-full border text-xs font-semibold ${stateConfigs.bg} ${stateConfigs.border} ${stateConfigs.color}`}>
          <span className="relative flex h-2 w-2">
            <span className={`animate-ping absolute inline-flex h-full w-full rounded-full opacity-75 ${stateConfigs.pulse}`}></span>
            <span className={`relative inline-flex rounded-full h-2 w-2 ${stateConfigs.pulse}`}></span>
          </span>
          {stateConfigs.label}
        </div>
      </div>

      <div className="flex gap-4 items-start">
        <div className={`p-3 rounded-2xl border ${stateConfigs.bg} ${stateConfigs.border} ${stateConfigs.color} mt-1 shrink-0`}>
          <Icon className="h-6 w-6" />
        </div>
        <div>
          <p className="text-zinc-300 text-sm font-semibold tracking-wide mb-1">State Machine: {state}</p>
          <p className="text-zinc-500 text-xs leading-relaxed">{stateConfigs.desc}</p>
        </div>
      </div>

      {/* Modern interactive simulated control details */}
      <div className="mt-6 pt-4 border-t border-zinc-800/50 flex justify-between items-center">
        <span className="text-[10px] text-zinc-600 font-mono">NODE_CLUSTER: ap-south-1</span>
        <button 
          disabled 
          className="text-xs text-zinc-500 hover:text-zinc-300 transition-colors border border-zinc-800/50 hover:bg-zinc-800/25 px-2.5 py-1 rounded-lg disabled:opacity-50 cursor-not-allowed font-medium"
        >
          Reset Breaker
        </button>
      </div>
    </div>
  );
}
