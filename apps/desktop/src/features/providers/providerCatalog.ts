import type { Model } from "../../shared/api";
import rawVendors from "./vendors.json";

export type ProviderProtocol = "anthropic" | "openai-responses" | "openai-chat";

interface RawPlan {
  id: string;
  name: string;
  chat?: string;
  responses?: string;
  anthropic?: string;
  chatFull?: boolean;
}

interface RawVendor {
  id: string;
  name: string;
  icon: string;
  plans?: RawPlan[];
  regions?: string[];
  templates?: { chat?: string; responses?: string; anthropic?: string };
  unsupported?: boolean;
  requiresEndpoint?: boolean;
}

export interface ProviderPlan {
  id: string;
  name: string;
  chat?: string;
  responses?: string;
  anthropic?: string;
  /** chat 地址已是完整请求 URL，请求时不再拼接端点。 */
  chatFull?: boolean;
}

export interface ProviderVendor {
  id: string;
  name: string;
  icon: string;
  plans: ProviderPlan[];
  unsupported: boolean;
  requiresEndpoint: boolean;
}

export interface ProviderEndpoint {
  baseUrl: string;
  useFullUrl: boolean;
  openaiEndpoint: string;
}

const iconModules = import.meta.glob("../../shared/assets/provider-icons/vendors/*", {
  eager: true,
  query: "?url",
  import: "default",
}) as Record<string, string>;

const iconUrls = new Map(
  Object.entries(iconModules).map(([path, url]) => [path.split("/").pop() ?? "", url]),
);

function fill(template: string, region: string): string {
  return template.replace("{region}", region);
}

function expandPlans(raw: RawVendor): ProviderPlan[] {
  if (raw.plans) return raw.plans;
  if (!raw.regions || !raw.templates) return [];
  const { chat, responses, anthropic } = raw.templates;
  return raw.regions.map((region) => ({
    id: region,
    name: region,
    chat: chat ? fill(chat, region) : undefined,
    responses: responses ? fill(responses, region) : undefined,
    anthropic: anthropic ? fill(anthropic, region) : undefined,
  }));
}

export const providerVendors: ProviderVendor[] = (rawVendors as RawVendor[]).map((raw) => ({
  id: raw.id,
  name: raw.name,
  icon: raw.icon,
  plans: expandPlans(raw),
  unsupported: Boolean(raw.unsupported),
  requiresEndpoint: Boolean(raw.requiresEndpoint),
}));

export function vendorIconUrl(icon: string): string | null {
  return iconUrls.get(icon)
    ?? iconUrls.get(`${icon}.svg`)
    ?? iconUrls.get(`${icon}.png`)
    ?? null;
}

export function isMaskIcon(icon: string): boolean {
  return !icon.endsWith("-color") && !icon.endsWith(".png");
}

/** 厂商控制台地址；没有收录时退回 API 端点域名。 */
const knownWebsites: Record<string, string> = {
  anthropic: "https://console.anthropic.com/settings/keys",
  openai: "https://platform.openai.com/api-keys",
  google: "https://aistudio.google.com/app/apikey",
  vertex: "https://console.cloud.google.com/vertex-ai",
  deepseek: "https://platform.deepseek.com",
  xai: "https://console.x.ai",
  meta: "https://llama.developer.meta.com",
  kimi: "https://platform.moonshot.cn/console/api-keys",
  zhipu: "https://open.bigmodel.cn/usercenter/apikeys",
  minimax: "https://platform.minimaxi.com/user-center/basic-information/interface-key",
  groq: "https://console.groq.com/keys",
  mistral: "https://console.mistral.ai/api-keys",
  voyage: "https://dash.voyageai.com/api-keys",
  "ollama-cloud": "https://ollama.com",
  nous: "https://portal.nousresearch.com",
  azure: "https://portal.azure.com",
  bedrock: "https://console.aws.amazon.com/bedrock",
};

export function vendorWebsite(vendor: ProviderVendor, plan: ProviderPlan | null): string | null {
  const known = knownWebsites[vendor.id];
  if (known) return known;
  const endpoint = plan?.chat ?? plan?.responses ?? plan?.anthropic;
  if (!endpoint) return null;
  try {
    return new URL(endpoint).origin;
  } catch {
    return null;
  }
}

export function planProtocols(plan: ProviderPlan): ProviderProtocol[] {
  const protocols: ProviderProtocol[] = [];
  if (plan.anthropic) protocols.push("anthropic");
  if (plan.responses) protocols.push("openai-responses");
  if (plan.chat) protocols.push("openai-chat");
  return protocols;
}

/** 自动选择协议的优先级：OpenAI Chat 兼容性最广，其次 Responses，最后 Anthropic。 */
const PROTOCOL_PREFERENCE: ProviderProtocol[] = ["openai-chat", "openai-responses", "anthropic"];

export function defaultProtocol(plan: ProviderPlan): ProviderProtocol | null {
  const protocols = planProtocols(plan);
  return PROTOCOL_PREFERENCE.find((protocol) => protocols.includes(protocol)) ?? protocols[0] ?? null;
}

/** 从探测成功的协议中自动选择：保留当前可用协议，否则按优先级取一个可用的。 */
export function autoProtocol(
  plan: ProviderPlan,
  working: ProviderProtocol[],
  current: ProviderProtocol | null,
): ProviderProtocol | null {
  const protocols = planProtocols(plan).filter((protocol) => working.includes(protocol));
  if (current && protocols.includes(current)) return current;
  return PROTOCOL_PREFERENCE.find((protocol) => protocols.includes(protocol)) ?? defaultProtocol(plan);
}

export function protocolEndpoint(plan: ProviderPlan, protocol: ProviderProtocol): ProviderEndpoint | null {
  if (protocol === "anthropic") {
    return plan.anthropic
      ? { baseUrl: plan.anthropic, useFullUrl: false, openaiEndpoint: "" }
      : null;
  }
  if (protocol === "openai-responses") {
    return plan.responses
      ? { baseUrl: plan.responses, useFullUrl: false, openaiEndpoint: "/v1/responses" }
      : null;
  }
  return plan.chat
    ? {
        baseUrl: plan.chat,
        useFullUrl: Boolean(plan.chatFull),
        openaiEndpoint: "/v1/chat/completions",
      }
    : null;
}

export function azurePlan(endpoint: string): ProviderPlan {
  const base = endpoint.trim().replace(/\/+$/, "");
  const root = /\/openai\/v1$/i.test(base) ? base : `${base}/openai/v1`;
  return {
    id: "default",
    name: "Azure OpenAI",
    chat: root,
    responses: root,
  };
}

function normalized(value: string): string {
  return value.trim().replace(/\/+$/, "").toLowerCase();
}

/** 判断一个已配置模型是否属于该供应商：按分组名、端点或 Azure 资源域名匹配。 */
export function isProviderModel(vendor: ProviderVendor, model: Model): boolean {
  if (model.group_name?.trim() === vendor.name) return true;
  if (vendor.id === "azure") return /(^|\.)openai\.azure\.com$/i.test(hostname(model.base_url));
  const base = normalized(model.base_url);
  return vendor.plans.some((plan) =>
    [plan.chat, plan.responses, plan.anthropic].some((endpoint) => endpoint && normalized(endpoint) === base),
  );
}

export function providerModelCount(vendor: ProviderVendor, models: Model[]): number {
  return models.filter((model) => isProviderModel(vendor, model)).length;
}

function hostname(value: string): string {
  try {
    return new URL(value.trim()).hostname.toLowerCase();
  } catch {
    return "";
  }
}
