import { Table } from '../common/types';

export interface RunningRequest {
  id: string;
  service: string;
  begin: Date;
}

export interface StatusState {
  online: boolean;
  runningRequests: Table<RunningRequest>;
  error: Error | null;
}
