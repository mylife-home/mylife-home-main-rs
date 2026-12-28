import { createReducer, PayloadAction } from '@reduxjs/toolkit';
import { arrayAdd, createTable, tableClear, tableSet } from '../common/reducer-tools';
import { ActionTypes, ActionPayloads, GitState, GitStatus, DEFAULT_STATUS, GitDiff, Feature, File, Chunk, GitDiffFile, GitDiffChunk } from './types';

const initialState: GitState = {
  notifierId: null,
  status: DEFAULT_STATUS,
  features: createTable<Feature>(),
  files: createTable<File>(),
  chunks: createTable<Chunk>(),
};

export default createReducer(initialState, (builder) => {
  builder.addCase(ActionTypes.SET_NOTIFICATION, (state, action: PayloadAction<ActionPayloads.SetNotification, ActionTypes.SET_NOTIFICATION>) => {
    state.notifierId = action.payload;
  });

  builder.addCase(ActionTypes.CLEAR_NOTIFICATION, (state) => {
    state.notifierId = null;
    state.status = DEFAULT_STATUS;
  });

  builder.addCase(ActionTypes.SET_STATUS, (state, action: PayloadAction<ActionPayloads.SetStatus, ActionTypes.SET_STATUS>) => {
    state.status = action.payload;
  });

  builder.addCase(ActionTypes.DIFF_DATA_SET, (state, action: PayloadAction<ActionPayloads.GitDiffDataSet, ActionTypes.DIFF_DATA_SET>) => {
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
      const feature = state.features.byId[file.feature];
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
  });

  builder.addCase(ActionTypes.DIFF_DATA_CLEAR, (state) => {
    tableClear(state.features);
    tableClear(state.files);
    tableClear(state.chunks);
  });

  builder.addCase(ActionTypes.DIFF_STAGE, (state, action: PayloadAction<ActionPayloads.GitDiffStage, ActionTypes.DIFF_STAGE>) => {
    const { type, id, stage } = action.payload;

    switch (type) {
      case 'all': {
        for (const file of Object.values(state.files.byId)) {
          file.staged = stage;
        }

        break;
      }

      case 'feature': {
        const feature = state.features.byId[id];
        for (const fileId of feature.files) {
          const file = state.files.byId[fileId];
          file.staged = stage;
        }

        break;
      }

      case 'file': {
        const file = state.files.byId[id];
        file.staged = stage;

        break;
      }
    }
  });
});

function createFile(state: GitState, file: GitDiffFile) {
  const fileId = file.to || file.from;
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