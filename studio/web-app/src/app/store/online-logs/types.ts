export interface OnlineLogsState {
  notifierId: string | null;
  items: LogItem[];
}

export interface LogError {
  message: string;
  name: string;
  stack: string;
}

export interface LogItem {
  id: string;
  name: string;
  instanceName: string;
  hostname: string;
  pid: number;
  level: number;
  msg: string;
  time: Date;
  err: LogError | null;
}
