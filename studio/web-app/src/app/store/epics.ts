import { combineEpics } from 'redux-observable';
import coreDesigner from './core-designer/epics';
import uiDesigner from './ui-designer/epics';

export default combineEpics(coreDesigner, uiDesigner);
