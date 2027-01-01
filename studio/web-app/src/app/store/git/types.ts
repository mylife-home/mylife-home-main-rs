import type { GitStatus, GitCommitResult, GitDiff, GitDiffFile, GitDiffChunk, GitDiffChange } from '../../api/git';
import { Table } from '../common/types';
export type { GitStatus, GitCommitResult, GitDiff, GitDiffFile, GitDiffChunk, GitDiffChange };

export const DEFAULT_STATUS: GitStatus = {
  branch: '<unknown>',
  changedFeatures: [],
  ahead: null,
  behind: null,
};

export interface Feature {
  id: string;
  files: string[];
}

export interface File extends Omit<GitDiffFile, 'chunks' | 'feature'> {
  id: string;
  name: string;
  chunks: string[];
  staged: boolean;
}

export interface Chunk extends GitDiffChunk {
  id: string;
}

export interface GitState {
  notifierId: string | null;
  status: GitStatus;

  // filled when we have diff data
  features: Table<Feature>;
  files: Table<File>;
  chunks: Table<Chunk>;
}
