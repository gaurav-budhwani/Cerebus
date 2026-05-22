"use client";

import React from "react";
import { LucideIcon } from "lucide-react";

interface StatCardProps {
  title: string;
  value: string | number;
  subtext: string;
  trend?: string;
  trendType?: "positive" | "negative" | "neutral";
  icon: LucideIcon;
  accentColor?: string;
}

export default function StatCard({
  title,
  value,
  subtext,
  trend,
  trendType = "neutral",
  icon: Icon,
  accentColor = "indigo",
}: StatCardProps) {
  const accentClasses = {
    indigo: {
      bg: "bg-indigo-600/10",
      border: "border-indigo-500/20",
      text: "text-indigo-400",
    },
    emerald: {
      bg: "bg-emerald-600/10",
      border: "border-emerald-500/20",
      text: "text-emerald-400",
    },
    rose: {
      bg: "bg-rose-600/10",
      border: "border-rose-500/20",
      text: "text-rose-400",
    },
    amber: {
      bg: "bg-amber-600/10",
      border: "border-amber-500/20",
      text: "text-amber-400",
    },
  }[accentColor] || {
    bg: "bg-zinc-600/10",
    border: "border-zinc-500/20",
    text: "text-zinc-400",
  };

  const trendColor = {
    positive: "text-emerald-400",
    negative: "text-rose-400",
    neutral: "text-zinc-500",
  }[trendType];

  return (
    <div className="relative overflow-hidden bg-zinc-900/40 backdrop-blur-md border border-zinc-800/80 rounded-2xl p-6 shadow-xl hover:shadow-2xl transition-all duration-300 group hover:-translate-y-1 hover:scale-[1.02] active:scale-[0.98]">
      {/* Visual Accent Glow on Hover */}
      <div className={`absolute top-0 right-0 h-24 w-24 rounded-full filter blur-3xl opacity-10 transition-opacity duration-300 group-hover:opacity-20 ${
        accentColor === "indigo" ? "bg-indigo-500" :
        accentColor === "emerald" ? "bg-emerald-500" :
        accentColor === "rose" ? "bg-rose-500" : "bg-amber-500"
      }`} />

      <div className="flex items-center justify-between mb-4">
        <span className="text-zinc-400 text-sm font-semibold tracking-wide">{title}</span>
        <div className={`p-2.5 rounded-xl border ${accentClasses.bg} ${accentClasses.border} ${accentClasses.text}`}>
          <Icon className="h-5 w-5" />
        </div>
      </div>

      <div className="flex items-baseline gap-2">
        <span className="text-3xl font-bold text-zinc-100 tracking-tight font-mono">{value}</span>
        {trend && (
          <span className={`text-xs font-bold ${trendColor}`}>
            {trend}
          </span>
        )}
      </div>

      <p className="text-xs text-zinc-500 mt-2 font-medium">{subtext}</p>
    </div>
  );
}
