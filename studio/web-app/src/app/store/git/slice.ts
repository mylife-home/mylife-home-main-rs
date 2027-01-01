import { createSlice, PayloadAction } from '@reduxjs/toolkit';
import { arrayAdd, createTable, tableClear, tableSet } from '../common/reducer-tools';
import type { GitCommit, GitRestore } from '../../api/git';
import { createSocketCall } from '../common/socket-call';
import { getGitDiffStagingFiles, getGitDiffDiscardFiles } from './selectors';
import { GitState, GitStatus, DEFAULT_STATUS, GitCommitResult, GitDiff, Feature, File, Chunk, GitDiffFile, GitDiffChunk } from './types';

const initialState: GitState = {
  notifierId: null,
  status: DEFAULT_STATUS,
  features: createTable<Feature>(),
  files: createTable<File>(),
  chunks: createTable<Chunk>(),
};

const slice = createSlice({
  name: 'git',
  initialState,
  reducers: {
    setNotification(state, action: PayloadAction<string>) {
      state.notifierId = action.payload;
    },

    clearNotification(state) {
      state.notifierId = null;
      state.status = DEFAULT_STATUS;
    },

    setStatus(state, action: PayloadAction<GitStatus>) {
      state.status = action.payload;
    },

    gitDiffDataSet(state, action: PayloadAction<GitDiff>) {
      // Try to keep staging
      const staging = state.files.allIds.filter(id => state.files.byId[id].staged);

      tableClear(state.features);
      tableClear(state.files);
      tableClear(state.chunks);

      for (const id of state.status.changedFeatures) {
        const feature: Feature = { id, files: [] };
        tableSet(state.features, feature, true);
      }

      for (const file of action.payload.files) {
        // A file outside every registered path belongs to no feature, and the
        // view groups by feature, so there is nowhere to show it.
        const feature = file.feature && state.features.byId[file.feature];
        if (!feature) {
          continue;
        }

        const id = createFile(state, file);
        arrayAdd(feature.files, id, true);
      }

      for (const id of staging) {
        const file = state.files.byId[id];
        if (file) {
          file.staged = true;
        }
      }
    },

    gitDiffDataClear(state) {
      tableClear(state.features);
      tableClear(state.files);
      tableClear(state.chunks);
    },

    // id is only omitted with 'all'
    gitDiffStage(state, action: PayloadAction<{ type: 'all' | 'feature' | 'file'; id?: string; stage: boolean }>) {
      const { type, id, stage } = action.payload;

      switch (type) {
        case 'all': {
          for (const file of Object.values(state.files.byId)) {
            file.staged = stage;
          }

          break;
        }

        case 'feature': {
          const feature = state.features.byId[id!];
          for (const fileId of feature.files) {
            const file = state.files.byId[fileId];
            file.staged = stage;
          }

          break;
        }

        case 'file': {
          const file = state.files.byId[id!];
          file.staged = stage;

          break;
        }
      }
    },
  },
});

export const { setNotification, clearNotification, setStatus, gitDiffDataSet, gitDiffDataClear, gitDiffStage } = slice.actions;
export default slice.reducer;

function createFile(state: GitState, file: GitDiffFile) {
  const fileId = (file.to || file.from)!; // a diff has at least one side
  const { feature, chunks, ...props } = file;
  const parts = fileId.split('/');
  const name = parts[parts.length - 1];
  const newFile: File = { id: fileId, name, chunks: [], staged: false, ...props };
  tableSet(state.files, newFile);

  for (const [index, chunk] of chunks.entries()) {
    const chunkId = `${fileId}/${index}`;
    createChunk(state, chunkId, chunk);
    newFile.chunks.push(chunkId);
  }

  return fileId;
}

function createChunk(state: GitState, id: string, chunk: GitDiffChunk) {
  const newChunk: Chunk = { id, ...chunk };
  tableSet(state.chunks, newChunk);
  return id;
}

export const gitRefresh = createSocketCall('git/gitRefresh', 'git/refresh');
export const gitDiff = createSocketCall<void, GitDiff>('git/gitDiff', 'git/diff', { resultAction: gitDiffDataSet });

export const gitCommit = createSocketCall<{ message: string }, GitCommitResult>('git/gitCommit', 'git/commit', {
  mapper: ({ message }, state): GitCommit => ({ message, files: getGitDiffStagingFiles(state) }),
  resultAction: ({ diff }) => gitDiffDataSet(diff),
});

export const gitRestore = createSocketCall<{ type: 'all' | 'feature' | 'file'; id?: string; }, GitDiff>('git/gitRestore', 'git/restore', {
  mapper: ({ type, id }, state): GitRestore => ({ files: getGitDiffDiscardFiles(state, type, id) }),
  resultAction: gitDiffDataSet,
});
