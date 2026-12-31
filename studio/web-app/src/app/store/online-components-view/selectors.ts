import { AppState } from '../types';
import { getTabsCount } from '../tabs/selectors';
import { TabType } from '../tabs/types';

export const hasOnlineComponentsViewTab = (state: AppState) => getTabsCount(state, TabType.ONLINE_COMPONENTS_VIEW) > 0;

const getOnlineComponentsView = (state: AppState) => state.onlineComponentsView;
export const getNotifierId = (state: AppState) => getOnlineComponentsView(state).notifierId;

export const getInstance = (state: AppState, id: string) => getOnlineComponentsView(state).instances.byId[id];
export const getPlugins = (state: AppState) => getOnlineComponentsView(state).plugins.byId;
export const getPlugin = (state: AppState, id: string) => getOnlineComponentsView(state).plugins.byId[id];
export const getComponents = (state: AppState) => getOnlineComponentsView(state).components.byId;
export const getComponent = (state: AppState, id: string) => getOnlineComponentsView(state).components.byId[id];
export const getState = (state: AppState, id: string) => getOnlineComponentsView(state).states.byId[id];
