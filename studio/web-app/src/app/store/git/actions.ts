import { createAction } from '@reduxjs/toolkit';
import type { GitCommit, GitRestore } from '../../api/git';
import { createSocketCall } from '../common/socket-call';
import { getGitDiffStagingFiles, getGitDiffDiscardFiles } from './selectors';
import { ActionTypes, ActionPayloads, GitDiff } from './types';

export const setNotification = createAction<ActionPayloads.SetNotification>(ActionTypes.SET_NOTIFICATION);
export const clearNotification = createAction<ActionPayloads.ClearNotification>(ActionTypes.CLEAR_NOTIFICATION);
export const setStatus = createAction<ActionPayloads.SetStatus>(ActionTypes.SET_STATUS);
export const gitDiffDataSet = createAction<ActionPayloads.GitDiffDataSet>(ActionTypes.DIFF_DATA_SET);
export const gitDiffDataClear = createAction<ActionPayloads.GitDiffDataClear>(ActionTypes.DIFF_DATA_CLEAR);
export const gitDiffStage = createAction<ActionPayloads.GitDiffStage>(ActionTypes.DIFF_STAGE);

export const gitRefresh = createSocketCall(ActionTypes.REFRESH, 'git/refresh');
export const gitDiff = createSocketCall<void, GitDiff>(ActionTypes.DIFF, 'git/diff', { resultAction: gitDiffDataSet });

export const gitCommit = createSocketCall<ActionPayloads.GitCommit, GitDiff>(ActionTypes.COMMIT, 'git/commit', {
  mapper: ({ message }, state): GitCommit => ({ message, files: getGitDiffStagingFiles(state) }),
  resultAction: gitDiffDataSet,
});

export const gitRestore = createSocketCall<ActionPayloads.GitRestore, GitDiff>(ActionTypes.RESTORE, 'git/restore', {
  mapper: ({ type, id }, state): GitRestore => ({ files: getGitDiffDiscardFiles(state, type, id) }),
  resultAction: gitDiffDataSet,
});
