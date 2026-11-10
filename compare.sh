echo "low-earth-orbit"
cat -e ~/SimuDTN/external/low-earth-orbit/v1.0/visibility.csv | head -2
cat -e ~/SimuDTN/external/low-earth-orbit/v1.0/a*.csv | head -2
cat -e ~/SimuDTN/external/low-earth-orbit/v1.0/p*.csv | head -2


echo ""
echo "Moon"
cat -e ~/SimuDTN/external/lunar-communication/v1.0/visibility.csv | head -2
cat -e ~/SimuDTN/external/lunar-communication/v1.0/a*.csv | head -2
cat -e ~/SimuDTN/external/lunar-communication/v1.0/p*.csv | head -2

echo ""
echo "Mars"
cat -e ~/SimuDTN/external/mars-communication/v1.0/visibility.csv | head -2
cat -e ~/SimuDTN/external/mars-communication/v1.0/a*.csv | head -2
cat -e ~/SimuDTN/external/mars-communication/v1.0/p*.csv | head -2
