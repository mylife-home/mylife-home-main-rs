import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';
import Typography from '@mui/material/Typography';

import { AppState } from '../../../store/types';
import { getComponent, getInstance, getPlugin } from '../../../store/online-components-view/selectors';
import { LinkTarget, Selection, SelectionType } from '../common';
import SelectionLink from '../selection-link';
import { Title } from './layout';
import Instance from './instance';
import Plugin from './plugin';
import Component from './component';

const Root = styled('div')(({ theme }) => ({
  height: '100%',
  boxSizing: 'border-box',
  overflow: 'auto',
  padding: theme.spacing(3, 4),
}));

const OFFLINE_MESSAGES: { [type in SelectionType]: string } = {
  instance: "Cette instance n'est plus en ligne.",
  plugin: "Ce plugin n'est plus en ligne.",
  component: "Ce composant n'est plus en ligne.",
};

interface DetailProps {
  selection: Selection | null;
  onSelect: (selection: Selection) => void;
}

const Detail: FunctionComponent<DetailProps> = ({ selection, onSelect }) => (
  <Root>
    {selection ? (
      <SelectionDetail selection={selection} onSelect={onSelect} />
    ) : (
      <Typography color="textSecondary">Sélectionnez un composant pour voir son détail.</Typography>
    )}
  </Root>
);

export default Detail;

const SelectionDetail: FunctionComponent<{ selection: Selection; onSelect: (selection: Selection) => void }> = ({ selection, onSelect }) => {
  const online = useSelector((state: AppState) => isOnline(state, selection));

  if (!online) {
    return (
      <>
        <Title type={selection.type} title={selection.display} />
        <Typography color="error">{OFFLINE_MESSAGES[selection.type]}</Typography>
      </>
    );
  }

  const renderLink = (target: LinkTarget) => <SelectionLink target={target} onSelect={onSelect} />;

  switch (selection.type) {
    case 'instance':
      return <Instance id={selection.id} renderLink={renderLink} />;
    case 'plugin':
      return <Plugin id={selection.id} renderLink={renderLink} />;
    case 'component':
      return <Component id={selection.id} onSelect={onSelect} />;
  }
};

function isOnline(state: AppState, { type, id }: Selection) {
  switch (type) {
    case 'instance':
      return !!getInstance(state, id);
    case 'plugin':
      return !!getPlugin(state, id);
    case 'component':
      return !!getComponent(state, id);
  }
}
