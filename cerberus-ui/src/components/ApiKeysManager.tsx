"use client";

import React, { useState } from "react";
import { Key, Copy, Check, Plus, ShieldCheck } from "lucide-react";

interface ApiKeyItem {
  key: string;
  tier: "Free" | "Pro" | "Enterprise";
  limit: number;
  status: "active" | "revoked";
}

export default function ApiKeysManager() {
  const [keys, setKeys] = useState<ApiKeyItem[]>([
    { key: "free_key_123", tier: "Free", limit: 10, status: "active" },
    { key: "pro_key_456", tier: "Pro", limit: 120, status: "active" },
    { key: "enterprise_key_789", tier: "Enterprise", limit: 1000, status: "active" },
  ]);
  
  const [newKeyTier, setNewKeyTier] = useState<"Free" | "Pro" | "Enterprise">("Free");
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const handleCopy = (key: string) => {
    navigator.clipboard.writeText(key);
    setCopiedKey(key);
    setTimeout(() => setCopiedKey(null), 1500);
  };

  const handleCreateKey = () => {
    const randomHex = Math.random().toString(16).substring(2, 8);
    const newKeyStr = `${newKeyTier.toLowerCase()}_key_${randomHex}`;
    const limit = newKeyTier === "Free" ? 10 : newKeyTier === "Pro" ? 120 : 1000;
    
    setKeys([...keys, { key: newKeyStr, tier: newKeyTier, limit, status: "active" }]);
  };

  return (
    <div className="bg-white/80 backdrop-blur-md border border-zinc-200 rounded-2xl p-6 shadow-sm relative overflow-hidden group">
      <div className="flex items-center justify-between mb-6">
        <div>
          <h3 className="font-bold text-zinc-900 text-base">API Key Credentials</h3>
          <p className="text-zinc-500 text-xs mt-1">Manage rate-limiting scopes and key credentials</p>
        </div>
        
        {/* Simple inline creator controls */}
        <div className="flex gap-2 items-center">
          <select 
            value={newKeyTier} 
            onChange={(e) => setNewKeyTier(e.target.value as any)}
            className="text-xs bg-white border border-zinc-200 rounded-lg px-2.5 py-1.5 text-zinc-700 font-medium focus:outline-none focus:border-indigo-500"
          >
            <option value="Free">Free Tier</option>
            <option value="Pro">Pro Tier</option>
            <option value="Enterprise">Enterprise</option>
          </select>
          <button 
            onClick={handleCreateKey}
            className="flex items-center gap-1 text-xs bg-indigo-600 hover:bg-indigo-500 text-white font-semibold px-3 py-1.5 rounded-lg transition-colors border border-indigo-500/20"
          >
            <Plus className="h-3.5 w-3.5" />
            Provision
          </button>
        </div>
      </div>

      <div className="space-y-3 max-h-56 overflow-y-auto pr-1">
        {keys.map((k) => (
          <div key={k.key} className="flex items-center justify-between p-3.5 rounded-xl border border-zinc-200 bg-zinc-50 hover:border-zinc-300 transition-colors">
            <div className="flex items-center gap-3.5">
              <div className={`p-2 rounded-lg border ${
                k.tier === "Free" ? "bg-zinc-100 border-zinc-200 text-zinc-600" :
                k.tier === "Pro" ? "bg-emerald-50 border-emerald-200 text-emerald-600" :
                "bg-indigo-50 border-indigo-200 text-indigo-600"
              }`}>
                <Key className="h-4 w-4" />
              </div>
              <div>
                <p className="text-xs font-mono text-zinc-800 font-semibold">{k.key}</p>
                <p className="text-[10px] text-zinc-500 font-medium">{k.tier} tier &bull; {k.limit} req/min limit</p>
              </div>
            </div>

            <div className="flex items-center gap-2">
              <span className="flex items-center gap-1 text-[10px] text-emerald-600 font-bold bg-emerald-50 border border-emerald-200 px-2 py-0.5 rounded-md">
                <ShieldCheck className="h-3 w-3" />
                Active
              </span>
              <button 
                onClick={() => handleCopy(k.key)}
                className="p-1.5 rounded-lg border border-zinc-200 hover:bg-zinc-100 text-zinc-400 hover:text-zinc-600 transition-colors"
              >
                {copiedKey === k.key ? <Check className="h-3.5 w-3.5 text-emerald-500" /> : <Copy className="h-3.5 w-3.5" />}
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
