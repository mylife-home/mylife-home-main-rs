import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';

import UiProjectList from './ui-project-list';
import CoreProjectList from './core-project-list';
import Online from './online';

// Three columns of the same width
const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,

  display: 'flex',
  flexDirection: 'row',

  '& > *': {
    width: 0,
    flex: 1,
  },
});

const StartPage: FunctionComponent = () => (
  <Root>
    <CoreProjectList />
    <UiProjectList />
    <Online />
  </Root>
);

export default StartPage;
