export type Edition = 'cli' | 'app';

export interface AdapterInfo {
  product: string;
  edition: Edition;
  launch: { program: string; args: string[] } | null;
  userConfig: string;
  projectMcp: string | null;
  projectSettings: string | null;
  projectSkills: string | null;
  source: string;
}

export interface Provider {
  baseUrl: string;
  apiKeyEnv: string;
  model?: string | null;
}

export interface McpServer {
  name: string;
  command?: string | null;
  args: string[];
  env: Record<string, string>;
  url?: string | null;
}

export interface Profile {
  name: string;
  provider?: Provider | null;
  skills: string[];
  mcp: McpServer[];
}

export interface Binding {
  path: string;
  profile: string;
}

export interface AppState {
  configPath: string;
  cwd: string;
  profiles: Profile[];
  bindings: Binding[];
  adapters: AdapterInfo[];
}

export interface ApplyResult {
  files: string[];
  warnings: string[];
  snapshotId?: string | null;
}

export interface SnapshotInfo {
  id: string;
  createdAtMs: number;
  product: string;
  edition: Edition;
  profile: string;
  files: string[];
}

export interface RollbackResult {
  snapshotId: string;
  profile: string;
  product: string;
  restored: string[];
  removed: string[];
}

export interface DoctorIssue {
  severity: 'error' | 'warning';
  message: string;
}
