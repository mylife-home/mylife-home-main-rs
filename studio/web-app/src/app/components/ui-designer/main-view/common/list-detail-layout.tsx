import { darken, styled, CSSObject } from '@mui/material/styles';
import List from '@mui/material/List';
import Toolbar from '@mui/material/Toolbar';
import Typography from '@mui/material/Typography';

import UploadZone from '../../../lib/upload-zone';

// Layout of the resources and of the styles: the list, and next to it the selected item

const rootStyle: CSSObject = {
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,

  display: 'flex',
  flexDirection: 'row',
};

export const Root = styled('div')(rootStyle);
export const UploadRoot = styled(UploadZone)(rootStyle);

export const ItemList = styled(List)({
  width: 500,
  overflowY: 'auto',
});

export const Detail = styled('div')({
  flex: 1,
  display: 'flex',
  flexDirection: 'column',
  alignItems: 'stretch',
});

export const DetailToolbar = styled(Toolbar)(({ theme }) => ({
  backgroundColor: darken(theme.palette.background.paper, 0.03),
}));

export const DetailTitle = styled(Typography)({
  flex: 1,
  textAlign: 'center',
});
