import type {} from '@mui/x-tree-view/themeAugmentation';
import { createTheme, responsiveFontSizes } from '@mui/material/styles';
import { blue, pink } from '@mui/material/colors';

export const theme = responsiveFontSizes(createTheme({
  breakpoints: {
    values: { xs: 0, sm: 600, md: 960, lg: 1280, xl: 1920 },
  },

  palette: {
    primary: blue,
    secondary: pink,
    background: {
      default: '#fafafa',
    },
  },

  typography: {
    fontSize: 10
  },

  spacing: 4,

  components: {
    MuiButton: {
      defaultProps: { size: 'small', color: 'inherit' },
    },
    MuiCheckbox: {
      styleOverrides: {
        root: { marginLeft: 4, marginRight: 4 },
        indeterminate: ({ theme }) => ({
          '&:not(.Mui-checked)': { color: theme.palette.text.secondary },
        }),
      },
    },
    MuiCssBaseline: {
      styleOverrides: (theme) => ({
        body: {
          ...theme.typography.body2,
          overflow: 'hidden',
        },
      }),
    },
    MuiFab: {
      defaultProps: { size: 'small' },
    },
    MuiFormControl: {
      defaultProps: { variant: 'standard', margin: 'dense', size: 'small' },
    },
    MuiIconButton: {
      defaultProps: { size: 'small' },
      styleOverrides: {
        sizeSmall: {
          // Adjust spacing to reach minimal touch target hitbox
          marginLeft: 4,
          marginRight: 4,
          padding: 12,
        },
      },
    },
    MuiListItemIcon: {
      styleOverrides: {
        root: { minWidth: 56 },
      },
    },
    MuiRadio: {
      styleOverrides: {
        root: { marginLeft: 4, marginRight: 4 },
      },
    },
    MuiSelect: {
      defaultProps: { variant: 'standard' },
    },
    MuiSimpleTreeView: {
      defaultProps: { itemChildrenIndentation: 17 },
    },
    MuiSlider: {
      defaultProps: { size: 'small' },
    },
    MuiTable: {
      defaultProps: { size: 'small' },
    },
    MuiTextField: {
      defaultProps: { variant: 'standard', margin: 'dense', size: 'small' },
    },
    MuiToolbar: {
      defaultProps: { variant: 'dense' },
    },
    MuiTreeItem: {
      styleOverrides: {
        content: { paddingTop: 0, paddingBottom: 0 },
      },
    },
    MuiTooltip: {
      defaultProps: { disableInteractive: true },
      styleOverrides: {
        tooltip: {
          fontSize: '0.6rem',
        },
      },
    },
  },
}));
