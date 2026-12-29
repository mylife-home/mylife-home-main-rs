import React, { FunctionComponent, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { makeStyles } from 'tss-react/mui';

import { useTabSelector } from '../../lib/use-tab-selector';
import QuickAccess from '../../lib/quick-access';
import { useSelectComponent } from '../selection';
import Component from './component';
import Binding from './binding';
import Multiple from './multiple';
import { getComponentIds, getComponentsMap, getSelectionType } from '../../../store/core-designer/selectors';

const useStyles = makeStyles({ name: 'selection-panel' })((theme) => ({
  container: {
    display: 'flex',
    flexDirection: 'column',
  },
  display: {
    flex: 1,
    overflow: 'auto',
  },
  componentSelector: {
    margin: theme.spacing(2),
  },
}));

const SelectionPanel: FunctionComponent<{ className?: string; }> = ({ className }) => {
  const { classes, cx } = useStyles();
  const selectComponent = useSelectComponent();
  const componentsIds = useTabSelector(getComponentIds);
  const componentsMap = useSelector(getComponentsMap);

  const list = useMemo(() => componentsIds.map(id => {
    const component = componentsMap[id];
    return { id, label: component.componentId };
  }), [componentsIds, componentsMap]);

  return (
    <div className={cx(classes.container, className)}>
      <QuickAccess className={classes.componentSelector} list={list} onSelect={selectComponent} />
      <DisplayDispatcher className={classes.display} />
    </div>
  );
};

export default SelectionPanel;

const DisplayDispatcher: FunctionComponent<{ className?: string; }> = ({ className }) => {
  const type = useTabSelector(getSelectionType);

  switch (type) {
    case 'binding':
      return (
        <Binding className={className} />
      );

    case 'component':
      return (
        <Component className={className} />
      );

    case 'components':
      return (
        <Multiple className={className} />
      );

    default:
      return null;
  }
}