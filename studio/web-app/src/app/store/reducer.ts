import { combineReducers } from 'redux';

import status from './status/slice';
import tabs from './tabs/slice';
import projectsList from './projects-list/slice';
import coreDesigner from './core-designer/slice';
import uiDesigner from './ui-designer/slice';
import onlineStatus from './online-status/slice';
import onlineLogs from './online-logs/slice';
import onlineHistory from './online-history/slice';
import onlineInstancesView from './online-instances-view/slice';
import onlineComponentsView from './online-components-view/slice';
import git from './git/slice';

export default combineReducers({
  status,
  tabs,
  projectsList,
  coreDesigner,
  uiDesigner,
  onlineStatus,
  onlineLogs,
  onlineHistory,
  onlineInstancesView,
  onlineComponentsView,
  git,
});
